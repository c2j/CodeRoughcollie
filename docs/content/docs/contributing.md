---
title: Contributing
linkTitle: Contributing
description: How to build, test, and contribute to CodeRoughcollie.
weight: 50
---

## Prerequisites {#prerequisites}

- Stable Rust toolchain per `rust-toolchain.toml` (components: rustfmt, clippy)
- Git submodules initialized (`git submodule update --init --recursive`) — `lib/*` crates are path dependencies

## Common commands {#common-commands}

```bash
cargo build -p cr-cli --release

# Pre-commit gates (same as CI; enumerate crates explicitly — do NOT use --workspace)
OUR_CRATES='-p cr-core -p cr-db -p cr-git -p cr-config -p cr-report -p cr-audit-static -p cr-audit-explain -p cr-audit-complexity -p cr-audit-impact -p cr-plugin -p cr-mcp-server -p cr-cli -p cr-server'
cargo fmt $OUR_CRATES -- --check
cargo clippy $OUR_CRATES -- -D warnings
cargo test $OUR_CRATES
```

Single-crate loop: `cargo test -p <crate> <test_name>`. The repo follows TDD — see `AGENTS.md` for the full workflow and the submodule policy (never edit `lib/*` directly; fix upstream and bump the pointer).

## Repository layout {#repo-layout}

- `crates/` — the 13 first-party crates
- `lib/` — git submodules (upstream sources; do not edit in place)
- `docs/` — design docs (`Design.md`, `UserGuide.md`, `BEST-PRATICE.md`, `CONTRIBUTING.md`) plus this documentation site
- `.github/workflows/` — `ci.yml` gates, `release.yml` cross-builds `coderc` via `cargo zigbuild -p cr-cli`

## Conventions {#conventions}

- Commit prefixes: `feat:` / `fix:` / `chore:` / `refactor:` / `docs:` / `test:` / `perf:` / `ci:` — English messages, one concern per commit.
- License: MIT OR Apache-2.0 dual.
- This docs site lives alongside the existing markdown docs under `docs/`; the Hugo content is under `docs/content/`.

## Where to go next {#next}

- [Architecture]({{< relref "architecture" >}}) — crate map and audit pipeline.
- [CLI reference]({{< relref "cli-reference" >}}) — the `coderc` surface.
- In-repo docs: `docs/UserGuide.md`, `docs/Design.md`, `docs/BEST-PRATICE.md`.
