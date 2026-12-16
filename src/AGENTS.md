# src/
> L2 | Parent: ../AGENTS.md

- `main.rs` 初始化 GPUI、窗口内确认框、桌面标识、便携设置、Windows 托盘、全局唤醒快捷键与单实例入口。
- `hub.rs` 协调项目、会话、壁纸、空闲休眠与侧栏。Windows 绘制会话时重新登记输入焦点。
- `hub/` 拆分设置、更新监测、会话重载、分组、快速切换、全文搜索和关闭确认。
- `chat.rs` 连接即可选模。按编号分流 RPC 回执，支持休眠释放与切回重连。通知侧栏分叉、提问、执行、等待和失败状态。
- `chat/` 按轮区分过程和结果。同步扩展条目、提示与用量。协调消息操作、排队、提问和助理菜单。
- `pi.rs` 核对安装和兼容性。RPC 默认与终端共用配置和技能。
- `pi/` 读取本机能力清单。接入 Pi 模块、信任记录与会话导入。
- `pi_auth.rs` 通过 Pi 查询模型和账户。用伪终端交互登录。
- `pi_config.rs` 默认编辑终端 Pi。显式命名配置按目录保存偏好。
- `pi_updates.rs` 核验官方版本。区分内核、模型目录和扩展更新。
- `jsonl.rs` 限制进程通信队列。确认旧进程退出后交还会话。
- `pty.rs` 为交互登录提供伪终端与子进程句柄。
- `settings.rs` 监听应用 JSONC。提供更新提醒、主题、语言和回复口吻偏好。
- `setups.rs` 解析各项目的 Pi 程序、目录及结构化 CLI 启动参数。
- `storage.rs` 原子替换配置，串行写出最新待保存快照。
- `sessions.rs` 定位 Pi 会话并检查占用。回放与编辑共用去除图片附注的正文。
- `sessions/` 汇总索引并分页读取摘要。复用本项目未改动的标题。
- `session_links.rs` 从工具参数和结果定位会话。已知项目提供打开入口。
- `session_search.rs` 搜索非归档会话的可见正文。支持字面和正则匹配。
- `wallpaper.rs` 调度扫描和轮换。图库打开时暂停轮换。同步替换壁纸与磨砂纹理。
- `wallpaper/` 分隔配置迁移、逐图压暗、本地索引、像素解码与磨砂纹理更新。
- `dock.rs` 按可用宽度调整面板。越界收起左栏后保留上次宽度。
- `file_tree.rs` 显示当前项目文件和 Git 状态。
- `diff.rs` 展示当前项目相对 Git 基线的改动。
- `attachments.rs` 后台准备文件路径或图片数据。区分主动选图和历史路径。
- `attachments/` 校验图片并在后台转换位图。每张图片最多传输 4 MiB。
- `text_input.rs` 支持输入法、选区、附件和撤销。编辑与问答独立保存草稿。
- `text_input/` 绘制主题编辑菜单。鼠标与快捷键共用输入框动作。
- `selectable.rs` 统一消息测量、选区和链接。短句避免末行只剩中文标点。
- `markdown.rs` 将 Pi 消息解析为可选择的富文本。代码和表格独立横滚。
- `highlight.rs` 按语法和主题缓存代码高亮结果。
- `plugins.rs` 按需启动外壳插件并分发请求。
- `plugins/` 定义插件表单和设置项。
- `ui.rs` 导出通用控件、玻璃绘制、金箔贴图和共享助理头像。
- `ui/` 定义控件、确认框、颜色、字体、加载动画及受限图片解码。
- `i18n.rs` 加载 Fluent 内置和用户语言目录。
- `keys.rs` 将统一按键描述转换为平台快捷键。
- `platform.rs` 封装原生窗口、进程和文件操作。
- `platform/` 按操作系统读取剪贴板；Windows 另提供任务栏通知区托盘小图标、显隐控制与全局快捷键监听。
- `window_frame.rs` 绘制自定义窗口边框并支持缩放。
- `single_instance.rs` 将后续启动请求转给当前实例。
- `open_url.rs` 解析项目和会话链接，供单实例入口使用。
- `updater.rs` 管理 iqpi 外壳自有更新状态机，触发按需下载与便携版重启切换。
- `updater/` 查询 esseener/iqpi 发布、核验 SHA-256 与自报版本，原地替换程序并保留 data 目录。
- `automation.rs` 仅供 macOS 调试构建驱动窗口检查。

[PROTOCOL]: Update this header on change, then check AGENTS.md
