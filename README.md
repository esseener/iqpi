<p align="center">
  <img src="site/img/iqpi-lockup.png" width="392" alt="iqpi">
</p>

<p align="center">让 Pi 住进你的桌面。</p>
<p align="center">
  <a href="https://github.com/esseener/iqpi/releases/latest">下载 Windows x64 便携版</a>
  · <a href="docs/README.zh-CN.md">使用指南</a>
  · <a href="LICENSE">MIT</a>
</p>

iqpi 用 Rust 和 [GPUI](https://www.gpui.rs/) 为 [Pi](https://github.com/earendil-works/pi) 提供原生桌面界面。你在窗口里发消息、切换模型、看文件改动。Pi 通过本机 RPC 运行模型和工具。

## 开始使用

1. 解压 Windows x64 便携包，运行 `iqpi.exe`。当前主分支会自动查找本机 Pi，聊天无需另开终端。
2. 找到 Pi 后沿用原安装。未找到时，选官方源、国内镜像或离线包安装 Pi 1.10.0 和配套 Node.js。已有安装支持 Pi 1.4.0 起的 1.x，已测试到 1.10.x。
3. 打开「模型与账户」登录或选择已配置的账户，添加项目，按 `Ctrl+N` 开始对话。输入 `/` 查看当前可用命令。

便携包的 `data/` 保存界面设置、壁纸偏好和侧栏布局。iqpi 默认与终端 Pi 共用 `~/.pi/agent` 里的账户、模型、设置、扩展和会话，尊重 `PI_CODING_AGENT_DIR` 和明确指定的项目启动配置。旧版程序旁的 `agent/` 保留在原处，不再自动读取或覆盖。

启动时即可查看本机可用模型，无需发消息。打开会话后，模型、思考等级和命令以该会话的 Pi 为准。外部修改配置后，当前会话空闲时自动重读。也可点模型选择器搜索框旁的刷新按钮。鼠标悬停可核对目录。

## 交互

- **对话**　默认收起执行过程。进度行显示当前工具和公开说明，点开查看步骤、参数和结果。回答下方可复制正文。编辑已发消息会创建分支，原会话仍保留。
- **图文输入**　在输入框右键或按 `Ctrl+V` 粘贴文字和截图。也可以直接把图片拖到目标会话。检查草稿后按 `Enter` 发送。
- **工作区**　单击左上角标志切换项目栏，右键打开助理菜单。按 `Ctrl+K` 查找会话或分组，按 `Ctrl+Shift+F` 搜索消息。会话支持置顶、分组、拖动排序、稍后处理和归档。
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

### 制作 Windows x64 离线包

在能联网的 Windows 电脑上用 PowerShell 7.2 或更高版本运行打包脚本。它从官方源下载固定版本，核对每个文件的校验值。

```powershell
pwsh -File script/bundle-pi-offline.ps1
```

把 `target/release/pi-1.10.0-windows-x64-offline.zip` 原样带到目标电脑，在首次启动页选择「导入离线包」。包内只有 Node.js 和 Pi 所需的原始依赖。模型服务仍需各自的连接方式与账户。

## 来源与许可

iqpi 基于 [Miroslaw Shpak 的 Pi GPUI](https://github.com/bytesbay/pi-gpui) 开发，沿用 [MIT 许可证](LICENSE) 并保留原作者署名。依赖项和字体的许可随发行包提供。Pi CLI 独立安装，模型服务和用户添加的扩展由 Pi 配置。

**English** · iqpi is a native Rust desktop client for the Pi agent. It uses the same Pi profile as your terminal and keeps desktop settings in `data/`. The main branch includes a Windows x64 setup guide for machines without Pi. Refresh the model picker to reload Pi configuration. Use `Ctrl+K` to switch sessions, `Ctrl+Shift+F` to search messages, and `Ctrl+V` to paste text or images. Expand a turn to inspect the tool calls and results.
