# .github/workflows/
> L2 | Parent: ../AGENTS.md

- `ci-macos.yml` 验证应用和图标变动后的 macOS 构建。
- `ci-windows.yml` 运行 Rust 测试并保存 Windows 便携包。
- `ci.yml` 验证应用和图标变动后的 Linux 构建。
- `release.yml` 在 `esseener/iqpi` 打 `v*` 标签时构建 Windows 便携包（配置证书时自动签名）、生成 `SHA256SUMS.txt`、`pi-compat.json` 与 `install-iqpi.ps1` 并发布到 GitHub Releases。
- `site.yml` 仅在上游仓库发布 pi-gpui.dev。

[PROTOCOL]: Update this header on change, then check AGENTS.md
