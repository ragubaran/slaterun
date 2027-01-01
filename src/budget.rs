use crate::config::{BudgetCfg, OnBreach, Price};
use crate::provider::Usage;
use serde_json::{Value, json};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Budget {
    cfg: BudgetCfg,
    spent: f64,
    tokens: u64,
    taken: u32,
    started: Instant,
    /// How many limit checks have run. It is the same on replay, unlike the clock.
    checks: u64,
    /// `Some` on replay: the check at which the original run passed `wall`, if it did.
    replayed_wall: Option<Option<u64>>,
    wall_hit: Option<u64>,
    warned: Vec<&'static str>,
    warnings: Vec<Value>,
}

impl Budget {
    pub fn new(cfg: &BudgetCfg) -> Self {
        Self {
            cfg: *cfg,
            spent: 0.0,
            tokens: 0,
            taken: 0,
            started: Instant::now(),
            checks: 0,
            replayed_wall: None,
            wall_hit: None,
            warned: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Replay takes the wall breach from the log instead of the clock.
    pub fn replay_wall(&mut self, at: Option<u64>) {
        self.replayed_wall = Some(at);
    }

    pub fn spent(&self) -> f64 {
        self.spent
    }

    /// The check at which `wall` stopped the run; recorded in `run.stop` so that replay stops there too.
    pub fn wall_hit(&self) -> Option<u64> {
        self.wall_hit
    }

    /// `budget.warn` payloads raised since the last call.
    pub fn take_warnings(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.warnings)
    }

    /// A passed limit stops the run, or with `on_breach: warn` is noted once per dimension.
    fn breach(&mut self, dim: &'static str, why: String, wall_check: Option<u64>) -> Result<(), String> {
        if self.cfg.on_breach == OnBreach::Stop {
            self.wall_hit = wall_check;
            return Err(why);
        }
        if !self.warned.contains(&dim) {
            self.warned.push(dim);
            let mut warning = json!({"dim": dim, "why": why});
            if let Some(check) = wall_check {
                warning["wall_check"] = check.into();
            }
            self.warnings.push(warning);
        }
        Ok(())
    }

    // ponytail: checked before a wake and before a model call, so a long call or tool can overrun `wall`;
    // cancel in-flight work if that matters.
    fn check_wall(&mut self) -> Result<(), String> {
        self.checks += 1;
        let Some(limit) = self.cfg.wall else { return Ok(()) };
        let passed = match self.replayed_wall {
            Some(at) => at == Some(self.checks),
            None => self.started.elapsed() > Duration::from_secs(limit),
        };
        if passed { self.breach("wall", format!("budget: wall time > {limit}s limit"), Some(self.checks)) } else { Ok(()) }
    }

    /// Refuses a call whose worst case would pass a limit. Tokens are deliberately estimated as bytes / 2.
    pub fn reserve(&mut self, price: Option<&Price>, request_bytes: usize, max_tokens: u32) -> Result<(), String> {
        self.check_wall()?;
        if let Some(limit) = self.cfg.tokens {
            let worst = worst_tokens(request_bytes, max_tokens);
            if self.tokens + worst > limit {
                let why = format!("budget: {} tokens used + {worst} worst case for the next call > {limit} limit", self.tokens);
                self.breach("tokens", why, None)?;
            }
        }
        let Some(limit) = self.cfg.usd else { return Ok(()) };
        let Some(p) = price else { return Err("budget.usd is set but the model has no price".into()) };
        let worst = worst_case(p, request_bytes, max_tokens);
        if self.spent + worst > limit {
            let why = format!("budget: ${:.4} spent + ${:.4} worst case for the next call > ${limit:.2} limit", self.spent, worst);
            self.breach("usd", why, None)?;
        }
        Ok(())
    }

    /// Charges the reserved worst case for a call that was billed but whose usage is unknown.
    pub fn charge_worst(&mut self, price: Option<&Price>, request_bytes: usize, max_tokens: u32) -> f64 {
        self.tokens += worst_tokens(request_bytes, max_tokens);
        let cost = price.map_or(0.0, |p| worst_case(p, request_bytes, max_tokens));
        self.spent += cost;
        cost
    }

    /// Adds the real tokens and cost of a call; prices are per 1M tokens.
    pub fn settle(&mut self, price: Option<&Price>, u: &Usage) -> f64 {
        self.tokens += u.input + u.output + u.cache_read + u.cache_write;
        let Some(p) = price else { return 0.0 };
        let cost = (u.input as f64 * p.input
            + u.output as f64 * p.output
            + u.cache_read as f64 * p.cached_input.unwrap_or(p.input)
            + u.cache_write as f64 * p.cache_write.unwrap_or(p.input * 1.25))
            / 1e6;
        self.spent += cost;
        cost
    }

    /// Counts one wake against `budget.steps`.
    pub fn step(&mut self) -> Result<(), String> {
        self.check_wall()?;
        self.taken += 1;
        match self.cfg.steps {
            Some(max) if self.taken > max => self.breach("steps", format!("budget: step {} > {max} steps", self.taken), None),
            _ => Ok(()),
        }
    }
}

fn worst_tokens(request_bytes: usize, max_tokens: u32) -> u64 {
    request_bytes.div_ceil(2) as u64 + u64::from(max_tokens)
}

fn worst_case(p: &Price, request_bytes: usize, max_tokens: u32) -> f64 {
    ((request_bytes as f64 / 2.0).ceil() * p.input + max_tokens as f64 * p.output) / 1e6
}

#[cfg(test)]
#[path = "tests/budget.rs"]
mod tests;
