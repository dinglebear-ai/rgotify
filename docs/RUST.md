---
title: "Set up Rust"
created: "2026-07-30"
updated: "2027-01-02"
doc_type: "guide"
status: "active"
owner: "gotify-rmcp"
audience:
  - "contributors"
  - "agents"
scope: "service"
source_of_truth: false
upstream_refs:
  - "https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md"
last_reviewed: "2026-07-13"
---

# Set up Rust

rgotify is built the same way as its sister servers. The full guide is [soma/docs/RUST.md](https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md).

## What you need

- Rust 1.99.1 (see `rust-toolchain.toml`)
- `clang` and `mold`, which make builds on Linux faster: `apt install clang mold`
- `just`, which runs the commands in the `Justfile` (optional): `cargo install just`

## Cargo settings

How fast it builds depends on `~/.cargo/config.toml` on your computer. See [soma/docs/RUST.md](https://github.com/dinglebear-ai/soma/blob/main/docs/RUST.md)
for what to put in it: the `sccache` build cache, the `mold` linker, the build
profiles and the number of jobs.

This repo has no `.cargo/config.toml` of its own, and no xtask crate.

Run `just sync-bin` to copy a new build into `bin/` and the plugin folder.
