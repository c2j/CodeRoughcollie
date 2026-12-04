---
title: Architecture
linkTitle: Architecture
description: The CodeRoughcollie workspace — 13 crates, the audit pipeline, and its upstream dependencies.
weight: 40
---

## Workspace layout {#workspace-layout}

CodeRoughcollie is a Cargo workspace (version **0.2.9**, MIT OR Apache-2.0, `rust-version = 1.75`) with 13 first-party crates under `crates/`:

| Crate | Role |
| ----- | ---- |
| `cr-core` | Audit engine core: types, traits, errors (zero IO) |
| `cr-db` | GaussDB connection layer: pool, auth, EXPLAIN execution |
| `cr-audit-static` | Static audit: SQL anti-patterns + Java security scanning |
| `cr-audit-explain` | Live execution-plan audit (real EXPLAIN ANALYZE) |
| `cr-audit-complexity` | Complexity scoring (reuses `ogsql-complexity`) |
| `cr-audit-impact` | Semantic impact analysis via `codeweb` call chains (phase 3) |
| `cr-plugin` | Plugin loading layer (phase 3) |
| `cr-git` | Git diff parsing, branch sync |
| `cr-config` | `.roughcollie.toml` + CSV manifest parsing |
| `cr-report` | Markdown / JSON / SARIF / CSV reports |
| `cr-mcp-server` | rmcp-based MCP server library (6 tools) |
| `cr-cli` | `coderc` binary entrypoint |
| `cr-server` | Axum HTTP API for audit records: `/api/health`, `POST /api/audit`, `/api/audit/{sha}`, `/api/audits/recent`, `/api/trend`, `/dashboard` |

## Upstream dependencies {#upstream-dependencies}

`lib/` holds git submodules consumed as path dependencies — changes there belong to the upstream repos, not this one:

| Submodule | Provides |
| --------- | -------- |
| `lib/ogexplain-analyzer` | `ogexplain-core` (28 diagnostic rule IDs) + `ogsql-complexity` |
| `lib/ogsql-parser` | SQL parser (also a git dep pinned to tag `v0.8.29`) |
| `lib/metamorphosis` | `metamorphosis-core`/`metamorphosis-rules` — SQL rewrite engine behind `suggest_fix` |
| `lib/rust-opengauss` | `gaussdb` + `tokio-opengauss` — GaussDB driver for live EXPLAIN |
| `lib/codeweb` | Semantic code graph for impact analysis (excluded from workspace members, pulled in as path dep) |
| `lib/astgrep` | AST grep engine for Java + SQL security rules |
| `lib/cr-rules` | Audit rule set |

## Audit pipeline {#audit-pipeline}

`coderc audit` resolves scope (project / files / manifest) → `cr-git` computes the diff against `baseline` (or scans `--full`) → `cr-audit-static` runs rule matching on SQL and Java → optionally `cr-audit-explain` executes EXPLAIN against GaussDB (`--no-db` or missing config degrades to static-only) → `cr-audit-complexity` scores → `cr-audit-impact` may query `codeweb` → `cr-report` renders Markdown/JSON/SARIF/CSV.

## Degradation {#degradation}

The tool is designed to work without a database: static rules always run; EXPLAIN-backed diagnostics are skipped with `--no-db` or when no DB is configured. `coderc doctor` isolates connectivity problems (TCP, auth, server info).
