# Security policy

## Supported versions

slaterun is in alpha. Only the latest commit on `main` (and the latest alpha release, once one exists) gets security fixes.

## Reporting a vulnerability

Please do not open a public issue. Report it privately through [GitHub private vulnerability reporting](https://github.com/ragubaran/slaterun/security/advisories/new).

Include the version or commit, your OS and kernel, the config, and the steps to reproduce. We aim to acknowledge a report within 7 days.

## Threat model

The sandbox around `shell`, functions, script participants and MCP servers limits **writes** and **network** access, and clears the environment so provider API keys do not reach tools. It does **not** limit **reads**: a command can read any file your user can. On Linux, `net: proxy` restricts the port, not the destination address, and a `shell` tool can modify a run log kept inside a writable directory if you pass `--allow-exposed-log`. The README section *Security & Sandbox* has the details.
