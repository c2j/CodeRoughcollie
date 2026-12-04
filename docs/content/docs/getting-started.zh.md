---
title: 快速上手
linkTitle: 快速上手
description: 构建 coderc、编写 .roughcollie.toml 并运行第一次审核。
weight: 10
---

## CodeRoughcollie 是什么 {#what-coderoughcollie-does}

CodeRoughcollie 是 GaussDB/openGauss 代码审核工具,结合**静态**与**动态**分析:

- **SQL 反模式检测**——通过 AST 精确匹配消费 `ogexplain-analyzer` 的 28 条诊断规则,另有静态 SQL/Java 安全规则。
- **复杂度评估**——复用 `ogsql-complexity`,评分口径与生态一致。
- **真实 EXPLAIN 分析**——可选连接 GaussDB 执行 EXPLAIN ANALYZE 获取实际代价与算子;无数据库时自动降级为静态分析(`--no-db`)。
- **语义影响分析**——`cr-audit-impact` 可调用 `codeweb` 做调用链分析(三期)。
- **修复建议**——`suggest_fix` MCP 工具通过 `metamorphosis` 规则重写 SQL。

## 构建 {#build}

按 `rust-toolchain.toml` 使用 stable 工具链。`lib/` 目录是作为 path 依赖的 git 子模块,需先初始化:

```bash
git clone https://github.com/c2j/CodeRoughcollie.git
cd CodeRoughcollie
git submodule update --init --recursive
cargo build -p cr-cli --release   # 产物:target/release/coderc
```

## 配置 {#configure}

`coderc` 默认读取工作目录下的 `.roughcollie.toml`(可用 `--config` 覆盖),其中声明项目、数据库、输出与插件。最小示例:

```toml
[projects.demo]
git_repo = "https://github.com/example/repo.git"
baseline = "main"
```

数据库配置块启用实时 EXPLAIN 分析;不配置(或加 `--no-db`)则只跑静态规则。`doctor` 命令验证连通性:

```bash
coderc doctor            # 别名:db-check
coderc doctor -v         # 服务器版本、GUC 参数等
```

## 运行第一次审核 {#first-audit}

纯静态、不需要数据库:

```bash
coderc audit --files src/sql/query.sql --no-db
coderc audit --baseline origin/main --no-db
coderc audit --files a.sql,b.sql --output-format json --output-path report.json
coderc audit --files query.sql --no-db --output-format sarif
```

针对已配置项目(默认按 baseline 做 `git diff`;`--full` 扫描 `git_repo` 下全部文件):

```bash
coderc audit --project demo
coderc audit --project demo --full
```

批量模式按 CSV 清单(`project,branch,files` 表头)逐条拉取并审核:

```bash
coderc audit --manifest audit.csv --output-format markdown
```

## 下一步 {#next-steps}

- [CLI 参考]({{< relref "cli-reference" >}})——`audit`/`doctor` 的全部参数。
- [MCP 工具]({{< relref "mcp" >}})——`cr-mcp-server` 暴露的 6 个工具。
- [架构]({{< relref "architecture" >}})——13 个 crate 的 workspace 与审核阶段如何协作。
