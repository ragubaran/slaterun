# Contributing

## Build and test

You need Linux or macOS (on Windows, use WSL2) and a stable Rust toolchain, 1.89 or newer. No API key is needed for the tests.

```sh
git clone https://github.com/ragubaran/slaterun && cd slaterun
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
sh scripts/test_install.sh
```

CI runs the same commands, plus a release build and `cargo deny --locked check licenses advisories`.

## Pull requests

- Branch from `main` and keep one change per pull request.
- Use [Conventional Commits](https://www.conventionalcommits.org/) subjects: `feat:`, `fix:`, `docs:`, `chore:`.
- Add a test for any change in behaviour.
- Under `docs/`, only `product.md`, `architecture.md` and `assets/` are tracked. Do not add other files there.

Report security problems privately, as described in [SECURITY.md](SECURITY.md).
