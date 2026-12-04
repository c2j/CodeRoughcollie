---
title: CLI reference
linkTitle: CLI reference
description: Every coderc subcommand and flag — audit and doctor.
weight: 20
---

Facts below come from the clap definitions in `crates/cr-cli/src/main.rs`.

## Synopsis {#synopsis}

```text
coderc <COMMAND>

COMMANDS:
    audit    Execute a code audit
    doctor   Diagnose database connectivity (TCP / auth / server info)
             alias: db-check
```

## audit {#audit}

```text
coderc audit [OPTIONS]
```

| Flag | Meaning |
| ---- | ------- |
| `--config <PATH>` | Config file (default `.roughcollie.toml`) |
| `--project <NAME>` | Audit one configured project (default: all projects in config) |
| `--full` | Full audit — scan every file under the project's `git_repo`, not just the git diff |
| `--baseline <BRANCH>` | Baseline branch (e.g. `main`, `origin/main`); `--project` mode only, overrides config |
| `--files <LIST>` | Comma-separated file list |
| `--dir <LIST>` | Comma-separated directory list (recursive, respects `.gitignore`) |
| `--manifest <FILE>` | CSV manifest (`project,branch,files`); pulls + audits each entry. Mutually exclusive with `--project`/`--files`/`--dir`/`--baseline`/`--codeweb-analyze` |
| `--output-format <FMT>` | `markdown` (default), `json`, `sarif`, `csv` |
| `--output-path <PATH>` | Output file |
| `--no-db` | Disable EXPLAIN; static rules only |
| `--diff-aware` | Line-level diff filtering (requires baseline): keep only findings on added/changed lines |
| `--codeweb-analyze` | Explicitly trigger `codeweb analyze` graph build (needs `[projects.x.codeweb] enabled=true`; failure only warns) |
| `--db-host`, `--db-name`, `--db-user`, `--db-password-env` | Override database connection settings from config |

### Modes {#modes}

- **Project mode** (`--project`): diffs against `baseline` (or `--full`), honoring `[projects.*]` config including `codeweb` graph integration.
- **Ad-hoc mode** (`--files`/`--dir`/`--baseline`): audit explicit paths against a baseline.
- **Manifest mode** (`--manifest`): CSV-driven batch — each row's repo is fetched, checked out to `branch`, pulled `--ff-only`, then audited; results merge into one multi-project report.

## doctor {#doctor}

```text
coderc doctor [OPTIONS]     # alias: db-check
```

| Flag | Meaning |
| ---- | ------- |
| `--config <PATH>` | Config file (default `.roughcollie.toml`) |
| `--db <NAME>` | Diagnose only the named database (default: all enabled) |
| `-v, --verbose` | Show server version, GUC parameters, and other details |

Exit code reflects the diagnostic result.

## Report formats {#report-formats}

`markdown`, `json`, `sarif` (for CI/security tooling), and `csv` are parsed by `cr_report::ReportFormat::parse`; unknown values fall back to Markdown.
