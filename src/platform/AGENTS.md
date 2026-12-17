# src/platform/
> L2 | Parent: ../AGENTS.md

- `autostart.rs` 管理 Windows `HKCU\...\Run` 便携正式版开机静默自启（`--minimized`）。
- `clipboard.rs` 读写文字、文件、PNG 与 Windows CF_DIB 图片。Windows 持锁期间安全访问剪贴板。
- `hotkey.rs` 解析、校验全局快捷键与 Windows Shift 符号键规范化；后台线程调用 `RegisterHotKey` 响应全局唤醒/隐藏。
- `tray.rs` 仅 Windows 编译；在隐藏顶层消息窗线程注册猫头鹰托盘图标，支持 `TaskbarCreated` 重建、新建对话/设置右键菜单、气球通知与点击直达。

[PROTOCOL]: Update this header on change, then check AGENTS.md
