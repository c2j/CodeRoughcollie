---
title: Getting started
linkTitle: Getting started
description: Build coderc, write a .roughcollie.toml, and run your first audit.
weight: 10
---

## What CodeRoughcollie does {#what-coderoughcollie-does}

CodeRoughcollie is a GaussDB/openGauss code-review tool combining **static** and **dynamic** analysis:

- **SQL anti-pattern detection** — consumes the 28 diagnostic rule IDs from `ogexplain-analyzer` via AST-precise matching, plus static SQL/Java security rules.
- **Complexity scoring** — reuses `ogsql-complexity` so scores share the ecosystem's scale.
- **Real EXPLAIN analysis** — optionally connects to GaussDB and runs EXPLAIN ANALYZE for actual costs and operators; without a database it degrades gracefully to static analysis (`--no-db`).
- **Semantic impact** — `cr-audit-impact` can shell out to `codeweb` for call-chain analysis (phase 3).
- **Fix suggestions** — the `suggest_fix` MCP tool rewrites SQL through `metamorphosis` rules.

## Build {#build}

Stable toolchain per `rust-toolchain.toml`. The `lib/` directory contains git submodules that are path dependencies — initialize them first:

```bash
git clone https://github.com/c2j/CodeRoughcollie.git
cd CodeRoughcollie
git submodule update --init --recursive
cargo build -p cr-cli --release   # binary: target/release/coderc
```

## Configure {#configure}

`coderc` reads `.roughcollie.toml` in the working directory (override with `--config`). It declares projects, databases, output settings, and plugins. Minimal example:

```toml
[projects.demo]
git_repo = "https://github.com/example/repo.git"
baseline = "main"
```

Database blocks enable live EXPLAIN analysis; omit them (or pass `--no-db`) for static-only audits. The `doctor` command verifies connectivity:

```bash
coderc doctor            # alias: db-check
coderc doctor -v         # server version, GUC parameters
```

## Run your first audit {#first-audit}

Static-only, no database:

```bash
coderc audit --files src/sql/query.sql --no-db
coderc audit --baseline origin/main --no-db
coderc audit --files a.sql,b.sql --output-format json --output-path report.json
coderc audit --files query.sql --no-db --output-format sarif
```

Against a configured project (uses `git diff` against the baseline by default; `--full` scans every file under `git_repo`):

```bash
coderc audit --project demo
coderc audit --project demo --full
```

Batch mode audits a CSV manifest (`project,branch,files` header) — the tool fetches, checks out, and pulls each repo before auditing:

```bash
coderc audit --manifest audit.csv --output-format markdown
```

## Next steps {#next-steps}

- [CLI reference]({{< relref "cli-reference" >}}) — every `audit`/`doctor` flag.
- [MCP tools]({{< relref "mcp" >}}) — the 6 tools exposed by `cr-mcp-server`.
- [Architecture]({{< relref "architecture" >}}) — the 13-crate workspace and how the audit phases fit together.
