---
title: 贡献指南
linkTitle: 贡献指南
description: 如何构建、测试并为 CodeRoughcollie 做贡献。
weight: 50
---

## 前置要求 {#prerequisites}

- `rust-toolchain.toml` 指定的 stable Rust 工具链(组件:rustfmt、clippy)
- 已初始化 git 子模块(`git submodule update --init --recursive`)——`lib/*` crate 是 path 依赖

## 常用命令 {#common-commands}

```bash
cargo build -p cr-cli --release

# 提交前门禁(与 CI 一致;显式枚举 crate——不要用 --workspace)
OUR_CRATES='-p cr-core -p cr-db -p cr-git -p cr-config -p cr-report -p cr-audit-static -p cr-audit-explain -p cr-audit-complexity -p cr-audit-impact -p cr-plugin -p cr-mcp-server -p cr-cli -p cr-server'
cargo fmt $OUR_CRATES -- --check
cargo clippy $OUR_CRATES -- -D warnings
cargo test $OUR_CRATES
```

单 crate 循环:`cargo test -p <crate> <test_name>`。仓库采用 TDD——完整工作流与子模块策略(严禁直接改 `lib/*`,应在上游修复并推进指针)见 `AGENTS.md`。

## 仓库布局 {#repo-layout}

- `crates/`——13 个自有 crate
- `lib/`——git 子模块(上游源码;勿在本仓库内修改)
- `docs/`——设计文档(`Design.md`、`UserGuide.md`、`BEST-PRATICE.md`、`CONTRIBUTING.md`)与本文档站
- `.github/workflows/`——`ci.yml` 门禁、`release.yml` 用 `cargo zigbuild -p cr-cli` 交叉构建 `coderc`

## 约定 {#conventions}

- 提交前缀:`feat:` / `fix:` / `chore:` / `refactor:` / `docs:` / `test:` / `perf:` / `ci:`——英文 message,一次 commit 一件事。
- 许可证:MIT OR Apache-2.0 双许可证。
- 本文档站与既有 markdown 文档同处 `docs/`;Hugo 内容在 `docs/content/` 下。

## 延伸阅读 {#next}

- [架构]({{< relref "architecture.zh.md" >}})——crate 图与审核流水线。
- [CLI 参考]({{< relref "cli-reference.zh.md" >}})——`coderc` 接口面。
- 仓库内文档:`docs/UserGuide.md`、`docs/Design.md`、`docs/BEST-PRATICE.md`。
