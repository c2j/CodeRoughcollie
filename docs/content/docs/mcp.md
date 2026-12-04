---
title: MCP tools
linkTitle: MCP tools
description: The six tools exposed by cr-mcp-server and how to wire an MCP client.
weight: 30
---

`cr-mcp-server` is a library crate (rmcp-based) that exposes CodeRoughcollie's audit operations to MCP clients over stdio. It is currently wired as a server library — there is no `coderc mcp` subcommand yet; clients embed `run_stdio()` or the consuming binary hosts it. Source: `crates/cr-mcp-server/src/server.rs`.

## Tools {#tools}

All tools return JSON strings. `list_rules` is static; the audit tools run `cr_audit_static` (anti-patterns), and `explain_sql`/`compare_baseline` additionally run `cr_audit_complexity` with thresholds 10.0/25.0 (see `server.rs`).

| Tool | Parameters | Description |
| ---- | ---------- | ----------- |
| `audit_sql` | `sql` | Audit inline SQL for anti-patterns; returns findings JSON |
| `explain_sql` | `sql` | Static anti-pattern detection **plus** complexity scoring; returns findings with rule IDs, severity, and suggestions |
| `list_rules` | — | All supported rule metadata: id, description, severity, category |
| `audit_files` | `files` | Read SQL files from disk and audit each; returns combined findings JSON |
| `compare_baseline` | `sql`, `baseline_score` | Compare a SQL complexity score against a baseline; returns delta and threshold findings |
| `suggest_fix` | `rule_id`, `sql` | Generate a fix suggestion — attempts a `metamorphosis` rewrite for the rule |

## Rule IDs {#rule-ids}

`list_rules` reports the 28 `ogexplain` diagnostic rule IDs (e.g. `SCAN-001`, `JOIN-001`, `SUBQ-001`, `TYPE-001`, `ANTI-003`/`005`/`007`) plus the static SQL anti-pattern rules `STATIC-DELETE-NO-WHERE`, `STATIC-SELECT-STAR`, and `STATIC-UPDATE-NO-WHERE`. Java security rules run through the `astgrep` integration inside `cr-audit-static`.

## Notes {#notes}

- The MCP surface is intentionally narrower than the CLI: no EXPLAIN/dynamic analysis, no project/manifest modes — it audits SQL text and files directly.
- Findings carry rule IDs, severity, and suggestions consistent with the CLI report pipeline.
