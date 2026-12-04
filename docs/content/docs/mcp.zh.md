---
title: MCP 工具
linkTitle: MCP 工具
description: cr-mcp-server 暴露的六个工具与 MCP 客户端接入方式。
weight: 30
---

`cr-mcp-server` 是基于 rmcp 的库 crate,通过 stdio 把 CodeRoughcollie 的审核能力暴露给 MCP 客户端。目前它作为服务库接入——还没有 `coderc mcp` 子命令;由消费它的二进制调用 `run_stdio()` 或自行托管。源码:`crates/cr-mcp-server/src/server.rs`。

## 工具清单 {#tools}

所有工具返回 JSON 字符串。`list_rules` 是静态的;审核类工具运行 `cr_audit_static`(反模式),`explain_sql`/`compare_baseline` 另跑 `cr_audit_complexity`,阈值为 10.0/25.0(见 `server.rs`)。

| 工具 | 参数 | 说明 |
| ---- | ---- | ---- |
| `audit_sql` | `sql` | 审核内联 SQL 的反模式,返回 findings JSON |
| `explain_sql` | `sql` | 静态反模式检测**加**复杂度评分;返回带规则 ID、严重级别与建议的 findings |
| `list_rules` | — | 全部支持规则的元数据:ID、描述、严重级别、类别 |
| `audit_files` | `files` | 读取磁盘上的 SQL 文件并逐个审核,返回合并 findings JSON |
| `compare_baseline` | `sql`、`baseline_score` | 将 SQL 复杂度评分与基线比较,返回差值与超阈值 findings |
| `suggest_fix` | `rule_id`、`sql` | 生成修复建议——尝试按规则做 `metamorphosis` 重写 |

## 规则 ID {#rule-ids}

`list_rules` 报告 28 个 `ogexplain` 诊断规则 ID(如 `SCAN-001`、`JOIN-001`、`SUBQ-001`、`TYPE-001`、`ANTI-003`/`005`/`007`),以及静态 SQL 反模式规则 `STATIC-DELETE-NO-WHERE`、`STATIC-SELECT-STAR`、`STATIC-UPDATE-NO-WHERE`。Java 安全规则经由 `cr-audit-static` 内的 `astgrep` 集成执行。

## 说明 {#notes}

- MCP 接口面刻意比 CLI 窄:没有 EXPLAIN/动态分析,没有 project/manifest 模式——直接审核 SQL 文本与文件。
- Findings 携带与 CLI 报告流水线一致的规则 ID、严重级别与建议。
