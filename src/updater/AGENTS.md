# src/updater/
> L2 | Parent: ../AGENTS.md

- `release.rs` 查询 `esseener/iqpi` 的 GitHub Releases。过滤自有 `iqpi-*` 资产并核验 `pi-compat.json` 与 `SHA256SUMS.txt`。
- `install.rs` 识别 Windows 便携版或平台应用包。校验自报版本号后暂存，退出时原地替换程序与许可并保留 `data/`。

[PROTOCOL]: Update this header on change, then check AGENTS.md
