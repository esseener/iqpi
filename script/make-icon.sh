#!/bin/sh
# [INPUT]: 标志和金箔两张原图及 Rust 工具链。
# [OUTPUT]: 生成或校验应用图标、站点贴图和分享预览。
# [POS]: 保留原构建入口，各平台调用同一个 Rust 生成器。
# [PROTOCOL]: Update this header on change, then check AGENTS.md
set -eu
cd "$(dirname "$0")/.."
exec cargo run --locked --example brand-icons -- "$@"
