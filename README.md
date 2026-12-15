<p align="center"><img src="site/img/icon-512.png" width="112" height="112" alt="iqpi"></p>

<h1 align="center">iqpi</h1>

<p align="center">让 Pi 住进你的桌面。</p>
<p align="center">
  <a href="https://github.com/esseener/iqpi/releases/latest">下载 Windows x64 便携版</a>
  · <a href="docs/README.zh-CN.md">使用指南</a>
  · <a href="LICENSE">MIT</a>
</p>

iqpi 用 Rust 和 [GPUI](https://www.gpui.rs/) 为 [Pi](https://github.com/earendil-works/pi) 提供原生桌面界面。你在窗口里发消息、切换模型、看文件改动。Pi 通过本机 RPC 运行模型和工具。

## 开始使用

1. 安装 Pi CLI，确认终端中 `pi --version` 能打印版本号。iqpi 1.0.0 支持 Pi 1.4.0 起的 1.x，本版在 1.10.0 上验证。使用 npm 版 Pi 时需要 Node.js。
2. 从 [Releases](https://github.com/esseener/iqpi/releases) 下载 `iqpi-1.0.0-x86_64-windows.zip`，解压到可写目录。运行其中的 `iqpi.exe`。
3. 打开「模型与账户」登录或选择已配置的账户，添加项目，按 `Ctrl+N` 开始对话。输入 `/` 查看当前可用命令。

便携包自带两个空目录。`data/` 保存界面设置和壁纸偏好，`agent/` 供 Pi 存放账户、扩展和会话。想沿用终端配置，请在启动配置里指定已有的智能体目录，或设置 `PI_CODING_AGENT_DIR`。升级时退出程序，保留两个目录及原壁纸文件。

## 交互

- **对话**　默认收起工具和思考过程。点进度行查看每一步，点结果复制正文。编辑已发消息并重新发送会创建分支，原会话仍保留。
- **工作区**　单击左上角标志收起或展开项目栏。拖动边界调宽度，双击恢复默认值。右键标志可打开助理菜单。
- **个性化**　整张壁纸铺满窗口。每张图能单独调整压暗程度，透明度和玻璃模糊程度也可分开调节。
- **Pi 引擎**　在设置里查看已安装版本和更新提醒。内核、模型目录、扩展分开更新。新增的 Pi 交互仍需外壳支持，兼容性说明见[使用指南](docs/README.zh-CN.md#版本和更新)。

## 从源码构建

仓库使用 Rust 1.90.0、edition 2024 和 GPUI 0.2.2。Windows 构建需要 MSVC C++ 生成工具和 Windows SDK。在项目根目录执行以下命令。

```powershell
cargo test --locked
cargo run --locked --example brand-icons -- --check
cargo build --release --locked
```

构建结果位于 `target/release/iqpi.exe`。生成包含依赖许可的发行包还需安装 cargo-about。

```powershell
cargo install cargo-about --locked --features cli --version 0.9.3
pwsh -File script/bundle-windows.ps1
```

## 来源与许可

iqpi 基于 [Miroslaw Shpak 的 Pi GPUI](https://github.com/bytesbay/pi-gpui) 开发，沿用 [MIT 许可证](LICENSE) 并保留原作者署名。依赖项和字体的许可随发行包提供。Pi CLI、模型服务和用户添加的扩展需单独安装或配置。

**English** · iqpi is a native Rust desktop client for the Pi agent. Install Pi first, then unpack the [Windows x64 release](https://github.com/esseener/iqpi/releases/latest) into a writable folder and launch `iqpi.exe`. Keep the `data` and `agent` directories when upgrading.
