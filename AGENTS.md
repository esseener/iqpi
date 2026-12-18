# Notes for coding agents

## iqpi 项目地图

Rust 1.90.0（edition 2024）+ GPUI 0.2.2 + Pi JSONL RPC。
iqpi 1.1.1 使用 MIT 许可证。Windows x64 发布便携包。
支持 Pi 1.4.0 起的 1.x，已适配到 1.10.x。
按启动配置探测 Pi 安装。默认每六小时查询官方版本。
Windows x64 仅在缺少 Pi 时提供安装引导。
官方源、国内镜像和离线包使用同一份锁定依赖。
首页通过无会话 RPC 读取本地模型。
打开会话即同步模型、命令和思考等级。
手动刷新和稳定的配置变更只在会话空闲后交接。
关闭联网提醒不影响本机探测。更新必须由用户发起。
内核使用 `pi update --self`。模型目录使用 `pi update --models`。
会话重载和终端交接都先等待旧进程退出。后台空闲会话超时自动休眠释放 Pi 进程，切回即重连；窗口隐藏或最小化时暂停高频轮询。
Pi 扩展单独操作。iqpi 外壳通过自有仓库 esseener/iqpi 的 Releases 在线检查，仅直连校验摘要后允许 HTTPS 镜像回退，原地替换便携版程序且不触碰 data 目录。Windows 提供原生任务栏托盘小图标、关闭策略询问/直接隐藏/退出与全局唤醒快捷键。
运行时命令由 Pi 提供。随包说明只补充名称和显示选项。
单击顶栏标志切换左栏。右键和更多菜单打开助理菜单。
侧栏拖动条上下渐隐。双击还原默认宽度。越过最窄位置可收起左栏。
侧栏的置顶、未读、稍后和归档状态只保存在 iqpi。查找会话时核对项目目录。
Ctrl 或 Shift 可多选会话。批量整理可撤销。删除和归档仅限单条。
悬停分组时可新建会话。组内草稿独立，发送后写入侧栏分组。
分叉与复制只继承同目录原会话的分组和置顶。已有的侧栏设置优先。
Ctrl+K 按项目、分组与标题快速切换。Ctrl+Shift+F 搜索消息正文。
侧栏显示 Pi 实际版本和括号中的外壳名 iqpi。
助理菜单和斜杠命令复用本机面板，`/mcp`、`/llama`、`/export`（HTML/JSONL）、`/changelog`、`models.json`、Setups CLI 开关与包资源矩阵（含上下文总览）均零终端运行。
窗口内确认框沿用玻璃与主题。默认选中取消。
关闭或移除项目前检查未发送内容。退出快捷键和系统关闭共用检查。
文件和文件夹选择保留系统对话框。
分享和反馈先核对活动分支，再由用户确认。
调用随包模块时需要对应 Pi 安装和 Node.js。
个人助理口吻仅用于壳内会话。启动参数指定的提示词优先。
默认每轮显示最终答复。进度条只预告公开说明。
展开过程同步显示思考和工具输出。长日志与参数可独立查看。
轮末公开消息和自动压缩摘要随过程展开。扩展私有条目不入会话。
缓存、摘要用量和推理缺失提醒沿用 Pi 当前配置的 notices 开关。
扩展标题、状态和文字组件可在独立弹层中查看与复制。
先确定会话列宽再测高。跟随底部时定位新答复首行。
编辑重发通过 Pi 分叉，保留原会话和未发草稿。
粘贴、拖放和选图共用图片准备流程。
原生图片发送使用 Pi RPC 的 images 字段。
右键菜单与快捷键共用输入框的编辑和撤销操作。
壁纸模式共用全窗投影。玻璃保留壁纸色相。
壁纸按路径记住单图压暗。全部统一时临时使用默认值。
玻璃透明度与模糊程度独立保存。打开图库时暂停轮换。

iqpi 探测原生 `pi-weixin-bridge` 的 CLI、状态目录与守护进程运行态。已安装时在 `ExternalMirror` 标签中实时同步活跃 JSONL 会话，不启动 Pi RPC 子进程。
微信专用标签通过 `~/.pi-weixin-bridge/daemon/local-api.json` 直连 127.0.0.1 本地 IPC：可发送文本与图片、切换模型与思考档位、开启新对话、显示实时流式思考/正文与耗时并请求停止；令牌仅保存在内存且不写入日志或诊断文本。未启用本地直连时显示只读磨砂状态栏。电脑端助手回复可配置同步推送到手机微信（不回显电脑提问）；分叉、克隆、改名与终端交接保持禁用。
桥接生命周期支持 `independent` 与 `follow_iqpi` 两种模式：独立模式不干预外部守护进程；跟随模式在启动探测后自动启动并在退出时同步停止，`--minimized` 托盘启动也执行首次探测。

- `src/` 应用入口、窗口、聊天、Pi 进程和便携配置。
- `assets/` 包含标志和金箔原图、控件图标、字体和 Fluent 语言。
- `extensions/` Pi 通信桥和按需运行的 Pi 模块适配器。
- `packages/` 上游包的分发源码。
- `resources/` 各平台图标、应用描述、权限和 Pi 安装清单。
- `script/` 构建、基准、许可和打包入口。
- `.github/` 平台检查、项目模板和发布流程。
- `docs/`、`examples/`、`site/` 文档、示例和项目网站。
- `Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml` 固定构建环境。
- `build.rs` 编译无框头像和金箔贴图。嵌入 Windows 图标和版本。
- `script/brand-frame.rs` 统一头像和平台图标的 1:1 居中框。原图自带透明通道，平台图标合成深曜石底座。
- `script/brand-icons.rs` 从同一原图生成各平台与站点的图标。
- `about.toml`、`about.hbs` 定义发行包依赖许可。

便携版仅用同级 `data/` 保存界面配置。
默认与终端 Pi 共用配置、模型、账户、技能和会话。
仅显式启动配置可另选目录。分发包不创建 agent 目录。

## Commit messages

Release notes and the changelog are generated from commit subjects, so every
commit on `main` follows Conventional Commits:

```
type(scope): subject
```

- **Lowercase, imperative, no trailing period, at most about 72 characters.**
  `fix(theme): load a theme file without a name instead of crashing`, not
  `Fixed crash.`
- **Write the subject for users of the app.** Say what changed for them, not
  which function moved: `feat(tabs): add close all button when several tabs are
  open`. The subject becomes a changelog line as it is.
- **One change per commit.** Two features or a feature and a fix are two
  commits, so each gets its own line.

Types and where they end up:

| Type | Use for | In the changelog |
|---|---|---|
| `feat` | something new a user can see or use | Added |
| `fix` | a bug fix a user would notice | Fixed |
| `perf` | faster or lighter, same behavior | Changed |
| `refactor` | code change without a visible effect | no |
| `docs` | README, docs/, comments | no (site texts use `docs(site)`) |
| `ci` | workflows | no |
| `chore` | releases, tooling, dependencies | no |
| `test` | tests only | no |

Scopes are optional; use the area of the app when there is a clear one:
`chat`, `tabs`, `sidebar`, `files`, `diff`, `theme`, `settings`, `plugins`,
`setups`, `updater`, `linux`, `windows`, `i18n`, `site`, `examples`, `dev`.

A change that breaks something users rely on (settings keys, plugin API,
supported pi versions) gets a `!` after the type and a `BREAKING CHANGE:` line
in the body: `feat(plugins)!: rename sessions.reload to sessions.refresh`.

Update the version in `Cargo.toml` and `Cargo.lock`. Commit it as
`chore: release X.Y.Z`. Run `script/release.sh` to push main and the tag.
Build and verify the Windows zip with `script/bundle-windows.ps1`.
Publish it with its SHA256SUMS.txt on GitHub Releases. The upstream signing
and website jobs run only in the upstream repository.

## Interface texts

The interface is translated (see `docs/LANGUAGES.md`), so a text the user sees
is never a string in the code:

- Write `t!("area-what-it-says")`, or `t!("id", name = value)` when the text
  has a `{ $name }`. A number passed as a value picks the plural form.
- Add the text to `assets/languages/en.ftl` and to every other file in that
  folder (`pl`, `ru`, `uk`, `zh-CN`), translated. `cargo test` fails while a
  language misses a text or uses a `{ $name }` English does not have.
- One sentence is one message. Don't glue translated pieces together.
- Left in English: errors a plugin gets back from the app, stderr logs, and
  whatever pi sends.
