---
title: 发布
linkTitle: 发布
description: CodeRoughcollie 的版本与发布方式。
weight: 200
---

## 发布 {#releases}

CodeRoughcollie 的版本号在 workspace `Cargo.toml` 的 `[workspace.package] version`(当前 **0.2.9**),GitHub tag 与版本对应。release 工作流用 `cargo zigbuild -p cr-cli` 交叉编译 `coderc` 二进制。

## 安装 {#installing}

从源码构建(`rust-toolchain.toml` 指定 stable):

```bash
git clone https://github.com/c2j/CodeRoughcollie.git
cd CodeRoughcollie
git submodule update --init --recursive   # 拉取 lib/* 上游 crate
cargo build -p cr-cli --release           # 产物:target/release/coderc
```

`coderc audit --no-db` 只跑静态规则,不需要数据库;实时 EXPLAIN 分析需要在 `.roughcollie.toml` 中配置 GaussDB 连接——见[快速上手]({{< relref "/docs/getting-started.zh.md" >}})。
