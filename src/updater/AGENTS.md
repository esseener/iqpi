# src/updater/
> L2 | Parent: ../AGENTS.md

- `release.rs` 查询 `esseener/iqpi` 发布，提供共享的 Windows 系统代理与 Schannel curl 配置，并在 API 限流时回退 `pi-compat.json` 与 `/releases/latest` 跳转探测。仅直连校验摘要后允许 HTTPS 镜像下载。
- `install.rs` 识别 Windows 便携版或平台应用包。校验自报版本号后暂存，退出时原地替换程序与许可并保留 `data/`。

[PROTOCOL]: Update this header on change, then check AGENTS.md
