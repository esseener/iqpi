# src/platform/
> L2 | Parent: ../AGENTS.md

- `clipboard.rs` 解析文字、图片和文件。Windows 持锁期间复制数据，关闭后再解码。
- `hotkey.rs` 解析、校验全局快捷键；Windows 后台线程调用 `RegisterHotKey` 响应全局唤醒/隐藏。
- `tray.rs` 仅 Windows 编译；在隐藏顶层消息窗线程注册金箔托盘图标，支持 `TaskbarCreated` 重建、开关热启停、多语言热更新与左/右键交互。

[PROTOCOL]: Update this header on change, then check AGENTS.md
