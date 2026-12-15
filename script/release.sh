#!/bin/sh
# [INPUT]: 已提交的 Cargo.toml 版本和本仓库的 origin。
# [OUTPUT]: 将当前提交和带注释的版本标签一起推到 main。
# [POS]: 只推送源码。核验便携包后另行上传 GitHub Release。
# [PROTOCOL]: Update this header on change, then check AGENTS.md
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
if [ -n "$(git status --porcelain)" ]; then
    echo "Commit your changes first." >&2
    exit 1
fi
if git rev-parse "v$version" >/dev/null 2>&1; then
    echo "v$version is already tagged; bump the version in Cargo.toml." >&2
    exit 1
fi
git tag -a "v$version" -m "iqpi $version"
git push --atomic origin HEAD:refs/heads/main "refs/tags/v$version"
echo "Pushed v$version. Attach the verified Windows zip and SHA256SUMS.txt to the release."
