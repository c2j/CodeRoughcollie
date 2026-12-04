---
title: CLI 参考
linkTitle: CLI 参考
description: coderc 的全部子命令与参数 —— audit 与 doctor。
weight: 20
---

以下内容取自 `crates/cr-cli/src/main.rs` 中的 clap 定义。

## 用法概要 {#synopsis}

```text
coderc <COMMAND>

COMMANDS:
    audit    执行代码审核
    doctor   诊断数据库连通性(TCP / 认证 / 服务端信息)
             别名:db-check
```

## audit {#audit}

```text
coderc audit [OPTIONS]
```

| 参数 | 说明 |
| ---- | ---- |
| `--config <PATH>` | 配置文件(默认 `.roughcollie.toml`) |
| `--project <NAME>` | 审核单个已配置项目(默认:配置中全部项目) |
| `--full` | 全量审核——扫描项目 `git_repo` 下所有文件,而非仅 git diff 变更 |
| `--baseline <BRANCH>` | Baseline 分支(如 `main`、`origin/main`);仅 `--project` 模式生效,覆盖配置 |
| `--files <LIST>` | 逗号分隔的文件列表 |
| `--dir <LIST>` | 逗号分隔的目录列表(递归遍历,遵守 `.gitignore`) |
| `--manifest <FILE>` | CSV 清单(`project,branch,files`);逐条 pull + 审核。与 `--project`/`--files`/`--dir`/`--baseline`/`--codeweb-analyze` 互斥 |
| `--output-format <FMT>` | `markdown`(默认)、`json`、`sarif`、`csv` |
| `--output-path <PATH>` | 输出文件路径 |
| `--no-db` | 禁用 EXPLAIN,仅静态规则 |
| `--diff-aware` | 行级 diff 过滤(需配合 baseline):只保留落在新增/变更行内的 findings |
| `--codeweb-analyze` | 显式触发 `codeweb analyze` 建图(需 `[projects.x.codeweb] enabled=true`;失败仅告警不中断) |
| `--db-host`、`--db-name`、`--db-user`、`--db-password-env` | 覆盖配置中的数据库连接项 |

### 模式 {#modes}

- **项目模式**(`--project`):对 `baseline` 做 diff(或 `--full` 全量),遵循 `[projects.*]` 配置,含 `codeweb` 建图集成。
- **临时模式**(`--files`/`--dir`/`--baseline`):对显式路径按 baseline 审核。
- **清单模式**(`--manifest`):CSV 驱动的批量审核——每行对应的仓库会 fetch、checkout 到 `branch`、`pull --ff-only` 后审核;结果合并为一份多项目报告。

## doctor {#doctor}

```text
coderc doctor [OPTIONS]     # 别名:db-check
```

| 参数 | 说明 |
| ---- | ---- |
| `--config <PATH>` | 配置文件(默认 `.roughcollie.toml`) |
| `--db <NAME>` | 仅诊断指定数据库(默认:全部启用的数据库) |
| `-v, --verbose` | 显示服务器版本、GUC 参数等详细信息 |

退出码反映诊断结果。

## 报告格式 {#report-formats}

`markdown`、`json`、`sarif`(供 CI/安全工具链)、`csv` 由 `cr_report::ReportFormat::parse` 解析;无法识别的值回退为 Markdown。
