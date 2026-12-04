---
title: Releases
linkTitle: Releases
description: How CodeRoughcollie is versioned and released.
weight: 200
---

## Releases {#releases}

CodeRoughcollie versions live in the workspace `Cargo.toml` (`[workspace.package] version`, currently **0.2.9**) and are tagged on GitHub. The release workflow builds the `coderc` binary with `cargo zigbuild -p cr-cli` for cross-compilation targets.

## Installing {#installing}

Build from source (stable toolchain per `rust-toolchain.toml`):

```bash
git clone https://github.com/c2j/CodeRoughcollie.git
cd CodeRoughcollie
git submodule update --init --recursive   # pulls the lib/* upstream crates
cargo build -p cr-cli --release           # binary: target/release/coderc
```

The `coderc audit` command does not need a database with `--no-db` (static rules only); live EXPLAIN analysis requires GaussDB connection settings in `.roughcollie.toml` — see [Getting started]({{< relref "/docs/getting-started.md" >}}).
