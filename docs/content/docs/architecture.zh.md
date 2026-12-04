---
title: 架构
linkTitle: 架构
description: CodeRoughcollie workspace——13 个 crate、审核流水线与上游依赖。
weight: 40
---

## Workspace 布局 {#workspace-layout}

CodeRoughcollie 是一个 Cargo workspace(版本 **0.2.9**,MIT OR Apache-2.0,`rust-version = 1.75`),`crates/` 下有 13 个自有 crate:

| Crate | 职责 |
| ----- | ---- |
| `cr-core` | 审核引擎核心:类型、trait、错误(零 IO) |
| `cr-db` | GaussDB 连接层:连接池、认证、EXPLAIN 执行 |
| `cr-audit-static` | 静态审核:SQL 反模式 + Java 安全扫描 |
| `cr-audit-explain` | 实时执行计划审核(真实 EXPLAIN ANALYZE) |
| `cr-audit-complexity` | 复杂度评分(复用 `ogsql-complexity`) |
| `cr-audit-impact` | 语义影响分析,经 `codeweb` 调用链(三期) |
| `cr-plugin` | 插件加载层(三期) |
| `cr-git` | Git diff 解析、分支同步 |
| `cr-config` | `.roughcollie.toml` + CSV 清单解析 |
| `cr-report` | Markdown / JSON / SARIF / CSV 报告 |
| `cr-mcp-server` | 基于 rmcp 的 MCP 服务库(6 个工具) |
| `cr-cli` | `coderc` 二进制入口 |
| `cr-server` | 基于 Axum 的审核记录 HTTP API:`/api/health`、`POST /api/audit`、`/api/audit/{sha}`、`/api/audits/recent`、`/api/trend`、`/dashboard` |

## 上游依赖 {#upstream-dependencies}

`lib/` 是作为 path 依赖消费的 git 子模块——其中的改动属于上游仓库,不在本仓库:

| 子模块 | 提供 |
| ------ | ---- |
| `lib/ogexplain-analyzer` | `ogexplain-core`(28 条诊断规则 ID)+ `ogsql-complexity` |
| `lib/ogsql-parser` | SQL 解析器(同时以 git 依赖固定在 tag `v0.8.29`) |
| `lib/metamorphosis` | `metamorphosis-core`/`metamorphosis-rules`——`suggest_fix` 背后的 SQL 重写引擎 |
| `lib/rust-opengauss` | `gaussdb` + `tokio-opengauss`——实时 EXPLAIN 用的 GaussDB 驱动 |
| `lib/codeweb` | 语义代码图,用于影响分析(不在 workspace members 中,以 path 依赖引入) |
| `lib/astgrep` | AST grep 引擎,用于 Java + SQL 安全规则 |
| `lib/cr-rules` | 审核规则集 |

## 审核流水线 {#audit-pipeline}

`coderc audit` 先确定范围(project / files / manifest)→ `cr-git` 对 `baseline` 计算 diff(或 `--full` 全量)→ `cr-audit-static` 对 SQL 与 Java 跑规则匹配 → 可选地 `cr-audit-explain` 对 GaussDB 执行 EXPLAIN(`--no-db` 或未配置数据库时降级为纯静态)→ `cr-audit-complexity` 评分 → `cr-audit-impact` 可查询 `codeweb` → `cr-report` 输出 Markdown/JSON/SARIF/CSV。

## 降级策略 {#degradation}

工具按无数据库可用设计:静态规则始终执行;EXPLAIN 类诊断在 `--no-db` 或未配置数据库时跳过。`coderc doctor` 可单独排查连通性(TCP、认证、服务端信息)。
