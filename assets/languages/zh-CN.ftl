# iqpi in Simplified Chinese. The source of every text is en.ftl next to this file;
# a text that is missing here is shown in English.
#
# Keep the ids and the { $names } as they are. Shortcuts are written the macOS
# way (⌘⇧R); on Linux and Windows the app shows them as Ctrl+Shift+R.

# The name of this language, in the language itself.
language-name = 简体中文

## The menu bar

menu-about = 关于助理
menu-check-for-updates = 检查 Pi 更新…
menu-settings = 设置…
menu-services = 服务
menu-hide = 隐藏助理
menu-hide-others = 隐藏其他
menu-show-all = 全部显示
menu-quit = 退出助理
menu-file = 文件
menu-new-session = 新建会话
menu-close-session = 关闭会话
menu-reload-sessions = 重新加载项目的会话
menu-reload-all-sessions = 重新加载所有会话
menu-add-project = 添加项目…
menu-search-sessions = 搜索会话…
menu-edit = 编辑
menu-undo = 撤销
menu-redo = 重做
menu-cut = 剪切
menu-copy = 复制
menu-copy-block = 复制整段
menu-paste = 粘贴
menu-select-all = 全选
menu-view = 显示
menu-left-panel = 左侧面板
menu-right-panel = 右侧面板
menu-files = 文件
menu-changes = 更改
menu-session-tree = 会话树
menu-change-model = 切换模型
menu-toggle-details = 展开或折叠步骤详情
menu-enter-full-screen = 进入全屏幕
menu-window = 窗口
menu-minimize = 最小化
menu-zoom = 缩放

## The title bar

titlebar-working = 运行中
titlebar-ready = 就绪
titlebar-stopped = 已停止
titlebar-settings = 设置
titlebar-search = 搜索
titlebar-session-tree = 会话树
titlebar-collapse-step-details = 折叠步骤详情
titlebar-expand-step-details = 展开步骤详情
titlebar-settings-and-more = 设置及更多
titlebar-left-panel = 左侧面板
titlebar-hide-left = 收起左栏
titlebar-show-left = 展开左栏
titlebar-logo-hint = { $action } · 右键打开助理菜单
titlebar-right-panel = 右侧面板
titlebar-downloading = 正在下载 { $version }
titlebar-restart-to-update = 重启以更新
titlebar-downloaded = 已下载版本 { $version }
titlebar-dismiss = 忽略
titlebar-minimize = 最小化
titlebar-restore = 还原
titlebar-maximize = 最大化
titlebar-close = 关闭

## The side panels

panel-projects = 项目
panel-resize = 拖动调整宽度，双击恢复默认
panel-files = 文件
panel-changes = 更改

## Tabs and the sidebar

hub-empty-no-projects = 选一个工作文件夹，我们就可以开始了。
hub-empty-no-session = 接着上次聊，或从新话题开始。
hub-add-project = 添加项目
hub-new-session = 新建会话
hub-close-question = 关闭“{ $title }”？
hub-close-about = pi 仍在这个会话中工作。关闭会话会停止运行，会话本身会保留。
hub-remove-drafts-question = 仍要从列表中移除这个项目吗？
hub-quit-question = 退出 iqpi？
hub-unsent-warning = 未发送的文字和附件会丢失。
hub-close-changed = 会话状态已变化，已取消关闭。
hub-close = 关闭
hub-cancel = 取消
hub-projects-not-saved = 无法保存项目列表：{ $error }
hub-settings = 设置
hub-close-settings = 关闭设置
hub-close-session = 关闭会话
hub-search-sessions = 搜索会话
# The menu of a side panel.
hub-move-to-the-left = 移到左侧
hub-move-to-the-right = 移到右侧
hub-hide-panel = 隐藏面板
hub-check-for-updates = 检查 Pi 更新
hub-about = 关于助理
hub-about-iqpi = 个人助理 { $version } · 由 Pi CLI 驱动
hub-quit = 退出
hub-reload-project = 重新加载这个项目的会话
hub-remove-while-running = 正在运行：请先停止
hub-remove-project = 从列表中移除
hub-hide-hidden-sessions = 收起已隐藏的会话
sidebar-switch = 快速切换会话
sidebar-switch-placeholder = 查找会话、项目或分组
sidebar-search-body = 搜索消息内容
sidebar-no-match = 没找到这个会话，可以在消息内容里继续找。
sidebar-you = 我
sidebar-extension = 扩展
sidebar-selected = 已选 { $count } 条
sidebar-organize = 整理所选会话
sidebar-cancel-selection = 取消选择
sidebar-batch-changed = 所选会话状态已改变，本次没有移动任何会话。
sidebar-pinned = 置顶
sidebar-working = 处理中
sidebar-active = 最近
sidebar-snoozed = 稍后处理
sidebar-settled = 已完成
sidebar-archived = 已归档
sidebar-waiting = 等你回复
sidebar-terminal = 终端中
sidebar-unread = 未读
sidebar-minutes = { $count } 分钟后
sidebar-pin = 置顶会话
sidebar-unpin = 取消置顶
sidebar-mark-read = 标为已读
sidebar-mark-unread = 标为未读
sidebar-group = 移入分组…
sidebar-group-name = 新分组名称
sidebar-create-group = 新建并移入分组
sidebar-ungroup = 移出分组
sidebar-settle = 标为完成
sidebar-reopen = 重新进行
sidebar-archive = 归档会话
sidebar-restore = 取消归档
sidebar-later = 稍后提醒…
sidebar-hour = 1 小时后
sidebar-four-hours = 4 小时后
sidebar-day = 明天此时
sidebar-week = 一周后
sidebar-wake = 现在处理
sidebar-organized = 已整理
sidebar-undo = 撤销
sidebar-back = 返回
sidebar-reveal = 打开文件所在位置
sidebar-more = 加载更早的会话
sidebar-row-changed = 会话状态已改变，请重新选择。
sidebar-archive-empty = Pi 还没有保存这段会话。
sidebar-restore-first = 请先在「已归档」中恢复会话。
sidebar-archive-busy = 请先结束任务并处理未发送的草稿，再归档这个会话。
sidebar-attach-busy = 请先完成这个会话的当前操作，再拖入文件。
hub-no-sessions-yet = 还没有会话
hub-loading-sessions = 正在加载会话…
# The "…" button on a session of the sidebar.
hub-more = 更多
# The eye button on a session of the sidebar.
hub-show-hidden-toggle = 显示
hub-hide-toggle = 隐藏
hub-move-to-trash = 移到回收站
hub-rename = 重命名
hub-show-session = 显示会话
hub-hide-session = 隐藏会话
hub-delete-menu = 删除…
hub-session-name = 会话名称
hub-pi-not-ready = pi 还没准备好，请稍后再试。
# { $holder } is the name of another program, or the text of hub-another-app.
hub-rename-open-elsewhere = 这个会话已在{ $holder }中打开。请在那里重命名，或先把它关闭。
hub-could-not-rename = 无法重命名会话：{ $error }
hub-close-all-about = 关闭会停止运行，会话本身会保留。
hub-delete-question = 删除会话“{ $title }”？
hub-delete-about = 会话将移到回收站，需要时可以恢复。
hub-delete-confirm = 删除
hub-delete-changed = 会话已变化或仍在运行，已取消删除。
hub-delete-open-elsewhere = 这个会话已在{ $holder }中打开。请先在那里关闭它。
hub-could-not-delete = 无法删除会话：{ $error }
hub-hidden-sessions = { $count } 个隐藏的会话

## Notices and questions of the window

hub-up-to-date = iqpi { $version } 已是最新版本。
hub-update-ready = iqpi { $version } 已就绪：请点按标题栏中的“重启以更新”。
hub-update-failed = 更新失败：{ $error }
hub-updated = 已更新到 iqpi { $version }（原版本 { $previous }）。
hub-restart-question = pi 仍在工作。仍要重启吗？
hub-restart-about = 正在进行的工作会停止，会话本身已保存。
hub-restart = 重启
hub-reload = 重新加载
hub-reload-skipped = 有 { $count } 个会话开始了新任务，已跳过重载。
hub-plugin-needs-session = 请先打开一个会话：插件没有地方插入文本。
# A iqpi:// link that points to a folder that is gone.
hub-link-no-project = 无法打开 { $url }：没有这个项目文件夹。
# The button of the folder picker.
hub-add = 添加
hub-picker-failed = 无法打开文件夹选择器：{ $error }
hub-project-still-running = “{ $project }”中仍有工作在运行。请先停止，再移除项目。
hub-add-a-project-first = 请先添加一个项目。
hub-another-app = 其他应用
hub-open-elsewhere = 这个会话已在{ $holder }中打开。请先在那里关闭它：pi 不会防止两个程序同时写入同一个会话文件。
hub-pi-being-checked = 仍在检查 pi，请稍后再试。
hub-pi-not-ready-steps = pi 还没准备好：请查看主区域中的步骤。
hub-reload-question = pi 正在 { $count } 个会话中工作。仍要重新加载吗？
hub-reloaded = 已重新加载 { $count } 个会话。

## When pi is missing, too old or too new

setup-checking-pi = 正在检查 pi…
# The chip at the bottom of the sidebar.
setup-chip-ready = pi { $version } (iqpi)
setup-chip-untested = pi { $version } (iqpi) · 未测试
setup-chip-not-installed = 未安装 pi
setup-chip-did-not-start = pi 未能启动
setup-chip-update-needed = pi { $version } · 需要更新
setup-chip-not-supported = pi { $version } · 暂不支持
setup-install-title = 安装 pi 即可开始
setup-install-about = iqpi 使用本机 Pi 运行会话。安装后可在设置中选择模型并查看配置目录。
setup-missing = 还没找到 Pi
setup-one-pi = 安装后，iqpi 和终端会共用 Pi 的模型、账户和会话。
setup-user-install = 仅为当前用户安装，pi 命令会加入用户 PATH。
setup-official = 官方源
setup-mirror = 国内镜像
setup-download-source = 下载源
setup-mirror-tip = 从 npmmirror 下载，校验与官方源一致。
setup-one-click = 安装 Pi { $version }
setup-offline-kit = 导入离线包
setup-kit-hint = 选择 pi-{ $version }-windows-x64-offline.zip
setup-download-step = 正在下载 Node.js… { $percent }%
setup-check-step = 正在校验安装包…
setup-install-step = 正在安装 Pi 和依赖…
setup-verify-step = 正在验证 Pi 启动…
setup-system-tools = 缺少系统下载或解压工具，请按文档安装 Pi。
setup-install-io = 无法写入安装目录，请检查磁盘空间和目录权限。
setup-unpack-failed = 解压失败，请检查磁盘空间后重试。
setup-kit-invalid = 离线包版本不符或文件损坏，请重新选择原始压缩包。
setup-download-failed = 下载未完成，可以切换下载源或使用离线包。
setup-node-invalid = Node.js 校验未通过，已停止安装。
setup-packages-failed = Pi 依赖安装失败，请检查磁盘空间或更换下载源。
setup-verify-failed = Pi 未能正常启动，已停止安装。
setup-install-conflict = 目标目录已存在或不可用，请重新检测已有 Pi。
setup-path-failed = Pi 已安装，终端仍需将 { $path } 加入用户 PATH。
setup-update-title = 更新 pi
setup-update-about = 已安装 pi { $version }。本应用需要 pi { $needed } 或更高版本。
setup-newer-title = pi { $major }.{ $minor } 比本应用新
setup-newer-about = 这个版本的 iqpi 支持 pi { $major }.x。更新版本的应用可能支持 pi { $installed }。
setup-failed-title = 无法启动 pi
setup-failed-about = 找到了 pi，但 `pi --version` 没有响应。
setup-copy = 复制
setup-check-again = 再次检查
setup-checks-on-return = 回到应用时也会再次检查
# Above a command to copy.
setup-installer = 安装脚本
setup-npm = 使用 npm 安装（Node.js 22.19+）
setup-pi-documentation = 安装指南
setup-unusual-place = 安装在不常见的位置？请把 PI_EXECUTABLE 设为它的路径，然后重新打开应用。
setup-run-in-a-terminal = 在终端中运行
setup-update-with-npm = 如果当前版本不支持此命令，请用原安装方式升级。
setup-found = 找到 { $program }
setup-check-for-updates = 检查更新
setup-check-pi-again = 再次检查 pi
setup-found-version = 在 { $program } 找到 pi { $version }
setup-error = 错误
setup-needs-node = pi 需要同一 PATH 中有 Node.js 22.19 或更高版本。

## Chat

chat-message-placeholder = 发消息，输入 / 查看命令…
# The name of a pasted picture in the message field.
attachment-image = 图片 { $number }
attachment-image-label = 图片
chat-link-checking = 正在检查 { $session }
chat-link-open = 打开 { $session }
chat-link-project-missing = 项目 { $project } 不在侧边栏中
chat-link-add-project = 这个会话属于 { $folder }。把该项目添加到侧边栏，就能在这里打开它。
chat-link-current = 这就是你当前所在的会话
chat-new-session = 新建会话
chat-could-not-start = 无法启动 { $program }：{ $error }
chat-pi-is-not-connected = pi 未连接
chat-unrecognized-line-from-pi = 无法识别 pi 的输出：{ $line }
chat-run-stopped = 运行已停止。
chat-retry = 重试 { $attempt }/{ $attempts }：{ $error }
chat-retry-restored = 重试成功，已恢复连接
chat-retry-stopped = 已停止重试
chat-retries-did-not-help = 重试无效
chat-compaction-failed = 压缩失败
chat-extension-error = 扩展 { $extension } 出错：{ $error }
chat-unknown-error = 未知错误
chat-go-back-not-in-tree = 无法跳转：这条消息不在 pi 的会话树中。
# What /session prints. { $context } is one of the two lines after this one.
chat-info =
    会话：{ $file }
    消息：你发了 { $from_you } 条，回答 { $answers } 条，工具调用 { $tool_calls } 次。
    Token：输入 { $input }，输出 { $output }，缓存读取 { $cache_read }。
    费用：${ $cost }。
    { $context }
chat-info-not-saved = 尚未保存
chat-info-context = 上下文：{ $tokens } / { $window }（{ $percent }%）。
chat-info-context-unknown = 上下文：下一次回答后才能知道。
chat-process-open = 查看过程
chat-process-close = 收起过程
chat-process-tools = 调用工具 { $count } 次
chat-no-final = 未收到最终答复
chat-message-copied = 已复制
chat-edit-message = 编辑并重新发送
chat-edit-wait = 等回复结束后再编辑
chat-edit-note = 编辑消息 · 重发会保留原会话
chat-edit-on-branch = 在新分支中编辑
chat-edit-send = 重新发送
chat-edit-images = 保留原图 { $count } 张
chat-edit-command = 请先取消编辑，再单独执行命令。
chat-edit-changed = 内容已变化。请检查修改后再发送。
chat-copied-the-last-answer = 已复制最后一条回答。
chat-nothing-to-copy = 还没有可复制的回答。
chat-exported-to = 已导出到 { $path }
chat-wait-to-clone = 请等 pi 空闲后再克隆。
chat-name-usage = 用法：/name <新的会话名称>
chat-wait-to-compact = 请等 pi 完成后再压缩。
chat-wait-to-move = 请等 pi 空闲后再在会话树中跳转。
chat-move-needs-extension = 在会话树中跳转需要本应用的 pi 扩展，但它无法写入应用数据文件夹。
chat-fork-not-a-point = 无法分叉：pi 没有把这条消息列为分叉点。
chat-fork-cancelled = 有扩展取消了分叉。
chat-search-models = 搜索模型…
chat-unknown-status = 状态未知
chat-pi-exited = pi 已退出（{ $status }）。
chat-status-forking = 正在分叉…
chat-status-moving = 正在会话树中跳转…
chat-status-compacting = 正在压缩上下文…
chat-status-loading = 正在加载历史…
chat-status-sending = 正在发送…
chat-status-waiting = 等你回答…
chat-status-running = 正在运行 { $tool }…
chat-status-writing = 正在回复…
chat-status-thinking = 正在思考…
chat-status-working = 正在处理…
chat-model = 模型
chat-restart-pi = 重启 pi
chat-steering-message = 补充说明
chat-live-log = 实时日志
chat-full-log = 完整日志
chat-summary-branch = 你所离开的分支的摘要
chat-summary-compacted = 上下文已压缩
chat-summary-stopped = 压缩已停止
chat-summary-failed = 压缩失败：{ $reason }
chat-summary-tokens = { $before } → { $after } token
chat-summary-from-tokens = 原有 { $before } token
chat-notice-cache-warm = 缓存已预热{ $note }{ $cost }
chat-notice-compaction-cost = 上下文压缩消耗 { $tokens } token{ $cost }
chat-notice-branch-cost = 分支摘要消耗 { $tokens } token{ $cost }
chat-notice-cache-miss = 缓存未命中，重新计费 { $tokens } token{ $cost }
chat-notice-cache-switch = 切换模型后缓存未命中，重新计费 { $tokens } token{ $cost }
chat-notice-cache-idle = 空闲 { $minutes } 分钟后缓存未命中，重新计费 { $tokens } token{ $cost }
chat-notice-dropped = { $provider } 省略了 { $count } 段推理记录{ $reason }
chat-fork-from-this-message = 从这条消息分叉
chat-fork-after-this-turn = 在这一轮之后分叉
chat-go-back-to-message = 回到这条消息并编辑
chat-go-back-to-this-answer = 回到这条回答
chat-loading-models = 正在加载模型…
chat-refresh-from = 重新加载 Pi 模型配置（{ $path }）
chat-refresh-models = 从 Pi 重新读取模型配置
chat-models-queued = 会话空闲后自动刷新模型
chat-models-protected = 为保护临时记录或启动参数，本会话暂不重连
home-model-none = Pi 已就绪，请先配置模型
home-model-active = { $model } · { $count } 个可用模型
home-model-count = Pi · { $count } 个可用模型
pi-model-directory = 当前 Pi 配置目录为 { $path }
home-pi-details = { $levels } 档思考 · { $commands } 条本地命令 · { $path }
chat-model-list-failed = 暂时无法获取模型列表
chat-retry-models = 重新获取
chat-no-available-models = 当前 Pi 没有可用模型，请先配置账户。
chat-no-models-match = 没有匹配的模型
chat-thinking-level = 思考强度
pi-level-off = 关闭
pi-level-minimal = 极低
pi-level-low = 低
pi-level-medium = 中等
pi-level-high = 高
pi-level-xhigh = 超高
pi-level-max = 最高
pi-more-options = 高级设置
wallpaper-more-options = 显示与轮换
wallpaper-library-options = 图库
pi-defaults-open = 默认模型与工具
settings-more-options = 更多设置
chat-change-model = 选择模型
chat-add-files = 添加文件或图片
chat-attach-failed = 未添加附件，请重新选择。
chat-images-text-only = 当前模型只支持文字。请换用支持图片的模型，草稿已保留。
chat-images-too-large = 图片合计超过 16 MiB，请分批发送。
chat-images-command = 这条命令不接收图片。请移除图片，或改成普通消息发送。
chat-steer-the-run = 补充到当前任务
chat-send = 发送
chat-not-sent = 没能发出这条消息。{ $reason }
chat-no-receipt = 连接中断，无法确认这条消息是否送达。
chat-restore-draft = 取回草稿
chat-stop = 停止当前任务
chat-compact-context = 压缩上下文
chat-loading-session-history = 正在加载会话历史…
chat-ready = 就绪
chat-choose-model-hint = 先选好模型，我们就可以开始了。
chat-empty-hint = Enter 发送  ·  Shift + Enter 换行
assistant-greeting = 今天想让我帮你做什么？
chat-short-placeholder = 发消息…
chat-steer-placeholder = 补充一句…
dialog-select-placeholder = 输入选项编号…
dialog-choose-above = 请在上方选择「是」或「否」
assistant-voice-title = 回复口吻
assistant-voice-about = 新建或重载会话后生效。启动配置里的自定义提示词优先。
assistant-voice-personal = 个人助理
assistant-voice-original = 跟随 Pi
chat-provider-error = 提供商出错
chat-response-interrupted = 已停止回复，前面的内容已保留。
chat-response-limit = 回复达到模型的输出上限，可发送“继续”接着看。
chat-status-preparing = 正在准备 { $tool }…
chat-hide-output = 隐藏输出
chat-show-output = 显示输出
chat-hide-summary = 隐藏摘要
chat-show-summary = 显示摘要
chat-hide-thought = 隐藏思考
chat-show-thought = 显示思考
# Under the first lines of a tool's output.
chat-more-lines = … 还有 { $count } 行
# Above the last lines of a tool's output.
chat-earlier-lines = … 前面还有 { $count } 行
# How fast an answer was written: "48 tok/s", "1.2k tokens in 25.7 s".
chat-speed-rate = { $rate } token/秒
chat-speed-detail = { $seconds } 秒输出 { $tokens } token
chat-copy-code = 复制代码
# Inside "Retry 2/3: …" when pi gives no reason.
chat-provider-error-short = 提供商出错

## Chat: the command menu, the session tree and the context ring

chat-select = 选择
chat-complete = 补全
chat-run = 运行
chat-add-the-skill = 添加技能
chat-close = 关闭
chat-loading-the-session-tree = 正在加载会话树…
chat-tree-empty = 这里还是空的：请先发送一条消息。
chat-your-message = 你的消息
chat-answer = 回答
chat-compaction-summary = 压缩摘要
chat-branch-summary = 分支摘要
chat-session-tree = 会话树
# Under the title: "12 entries, 2 branch points".
chat-tree-summary = { $entries ->
   *[other] { $entries } 条记录
}，{ $branches ->
    [0] 没有分支
   *[other] { $branches } 个分支点
}
chat-move = 移动
chat-branches = 分支
chat-go-here = 跳到这里
chat-go-here-summarize = 跳到这里，并为离开的分支生成摘要
chat-fork-into-a-new-session = 分叉为新会话
chat-context-compacted = 上下文已压缩
chat-branch-summary-of = 分支摘要：{ $text }
# Who wrote an entry of the tree.
chat-tree-you = 你
# A mark on the entry of the tree the session is at.
chat-tree-current = 当前
chat-context-used = 上下文已用 { $percent }%
chat-context-usage = 上下文用量
chat-context-used-of = 已用 { $percent }% · { $tokens } / { $window } token
chat-context-known-later = 下一次回答后才能知道 · { $window } token
chat-unknown-for-this-model = 这个模型的数值未知
chat-compacts-automatically-at = 用到 { $percent }% 时自动压缩
chat-automatic-compaction-is-off = 自动压缩已关闭
chat-context-window = 上下文窗口
chat-last-turn = 上一轮
chat-cache-share = { $percent }% 来自缓存
chat-expires-in = 过期倒计时
# Instead of the time left, in "Expires in".
chat-cache-expired = 已过期
chat-prompt-cache = 提示词缓存
chat-plan-limits = 套餐限额
# { $time } is one of the "until" texts below: "3 hr 25 min".
chat-resets-in = { $time }后重置
# { $limit } is one of the "limit" texts below: "weekly limit".
chat-limit-used = { $limit }已用 { $percent }%
chat-last-answer = 最后一条回答
chat-speed = 速度
chat-written = 输出
chat-this-session = 本会话
chat-input-output = 输入 / 输出
chat-cache-read-write = 缓存读取 / 写入
chat-cost = 费用
chat-subscription = 订阅
chat-footer-context = 上下文 { $percent }% ({ $tokens }/{ $window })
chat-footer-context-short = 上下文 { $percent }%
chat-footer-context-window = 上下文 —/{ $window }
chat-footer-cache = 缓存 { $percent }%
chat-footer-thinking = 思考：{ $level }
chat-footer-tools = 工具 { $count }
chat-footer-tool-running = 工具 { $count } · { $name }

## Chat: the commands after "/"

# Where a command of the menu comes from, shown next to it.
slash-source-app = 应用
slash-source-terminal = 终端
slash-terminal-guide = 在原生 Pi 终端中使用
slash-thinking = 查看或切换思考等级
slash-level = [等级]
slash-resume = 查找并继续之前的对话
cmd-scope = 设置轮换模型
cmd-keys = 快捷键
cmd-assistant-menu = 助理菜单
cmd-no-files = 请先移除附件。反馈只接收文字，附带的对话可以在下一步选择。
cmd-import = 导入会话
cmd-import-path = [JSONL 文件路径]
cmd-share = 分享会话
cmd-trust = 项目信任
cmd-bug = 向 Pi 反馈问题
cmd-bug-hint = 遇到了什么问题？（选填）
cmd-review = 请确认这次操作
cmd-no-matches = 没有匹配的快捷键
cmd-wait = 请等当前任务结束后再操作。
cmd-processing = 正在处理…
cmd-folder = 打开所在文件夹
cmd-no-sdk = 此操作需要与当前 Pi 版本匹配的本机模块和 Node.js。
cmd-sdk-error = Pi 未能完成操作。请检查安装和网络状态。
cmd-empty = 这段会话还没有可用的本地记录。
cmd-too-large = 会话文件超过 128 MiB。请先导出较短的分支。
cmd-offline = Pi 处于离线模式，联网操作已停用。
cmd-no-summary = Pi 无法用当前模型生成摘要，请选择其他附件方式。
cmd-bad-keys = 无法读取当前 Pi 的快捷键配置。
keys-app = 薄壳
keys-terminal = Pi 终端
keys-search = 搜索操作或按键…
keys-newline = 换行
keys-model-list = 模型列表
keys-session-list = 会话列表
keys-dialog-list = 选择菜单
keys-text-editor = 输入框
keys-fullscreen = 全屏对话
keys-conversation = 会话
keys-fullscreen-toggle = 切换全屏
keys-open-tab = 切换到第 1 至 9 个会话
scope-add-shown = 选中匹配项
scope-clear-shown = 取消匹配项
scope-list-missing = 已选模型暂时都不可用，请至少选择一个可用模型。
trust-force = 启动参数 { $flag } 优先于保存的信任决定。
import-external = 打开另一个项目时，Pi 将使用该项目的启动配置和信任设置。
keys-unbound = 未绑定
keys-pi-tui-editor-cursorup = 光标上移
keys-pi-tui-editor-cursordown = 光标下移
keys-pi-tui-editor-historyprevious = 上一条输入记录
keys-pi-tui-editor-historynext = 下一条输入记录
keys-pi-tui-editor-cursorleft = 光标左移
keys-pi-tui-editor-cursorright = 光标右移
keys-pi-tui-editor-cursorwordleft = 向左移动一个词
keys-pi-tui-editor-cursorwordright = 向右移动一个词
keys-pi-tui-editor-cursorlinestart = 移到行首
keys-pi-tui-editor-cursorlineend = 移到行尾
keys-pi-tui-editor-jumpforward = 向后查找字符
keys-pi-tui-editor-jumpbackward = 向前查找字符
keys-pi-tui-editor-pageup = 向上翻页
keys-pi-tui-editor-pagedown = 向下翻页
keys-pi-tui-editor-deletecharbackward = 删除前一个字符
keys-pi-tui-editor-deletecharforward = 删除后一个字符
keys-pi-tui-editor-deletewordbackward = 删除前一个词
keys-pi-tui-editor-deletewordforward = 删除后一个词
keys-pi-tui-editor-deletetolinestart = 删除到行首
keys-pi-tui-editor-deletetolineend = 删除到行尾
keys-pi-tui-editor-yank = 粘贴刚剪下的内容
keys-pi-tui-editor-yankpop = 换成上次剪下的内容
keys-pi-tui-editor-undo = 撤销
keys-pi-tui-input-newline = 换行
keys-pi-tui-input-submit = 提交输入
keys-pi-tui-input-tab = 制表符或自动补全
keys-pi-tui-input-copy = 复制所选内容
keys-pi-tui-select-up = 选择上一项
keys-pi-tui-select-down = 选择下一项
keys-pi-tui-select-pageup = 选项上翻一页
keys-pi-tui-select-pagedown = 选项下翻一页
keys-pi-tui-select-confirm = 确认选择
keys-pi-tui-select-cancel = 取消选择
keys-pi-tui-altscreen-pageup = 对话向上翻一页
keys-pi-tui-altscreen-pagedown = 对话向下翻一页
keys-pi-tui-altscreen-halfpageup = 对话向上翻半页
keys-pi-tui-altscreen-halfpagedown = 对话向下翻半页
keys-pi-tui-altscreen-lineup = 对话向上滚动一行
keys-pi-tui-altscreen-linedown = 对话向下滚动一行
keys-pi-tui-altscreen-previousprompt = 跳到上一条提问
keys-pi-tui-altscreen-nextprompt = 跳到下一条提问
keys-pi-tui-altscreen-search = 搜索对话内容
keys-pi-tui-altscreen-searchnext = 下一个搜索结果
keys-pi-tui-altscreen-searchprevious = 上一个搜索结果
keys-pi-tui-altscreen-searchclose = 关闭对话搜索
keys-pi-tui-altscreen-top = 滚动到顶部
keys-pi-tui-altscreen-bottom = 滚动到底部
keys-pi-app-interrupt = 取消或停止任务
keys-pi-app-clear = 清空输入框
keys-pi-app-exit = 输入为空时退出
keys-pi-app-suspend = 暂停并转入后台
keys-pi-app-thinking-cycle = 切换思考等级
keys-pi-app-thinking-save = 保存思考等级
keys-pi-app-model-cycleforward = 切到下一个模型
keys-pi-app-model-cyclebackward = 切到上一个模型
keys-pi-app-model-select = 打开模型选择器
keys-pi-app-tools-expand = 展开或收起工具输出
keys-pi-app-thinking-toggle = 显示或隐藏思考过程
keys-pi-app-session-togglenamedfilter = 切换已命名会话筛选
keys-pi-app-editor-external = 在外部编辑器中打开
keys-pi-app-message-copy = 复制选中内容或最近一条回复
keys-pi-app-message-followup = 把消息排到下一轮
keys-pi-app-message-dequeue = 将排队消息放回输入框
keys-pi-app-clipboard-pasteimage = 粘贴图片、文字或 macOS 文件
keys-pi-app-session-new = 新建会话
keys-pi-app-session-tree = 打开会话树
keys-pi-app-session-fork = 从当前会话创建分支
keys-pi-app-session-resume = 恢复会话
keys-pi-app-tree-foldorup = 折叠会话分支或上移
keys-pi-app-tree-unfoldordown = 展开会话分支或下移
keys-pi-app-tree-editlabel = 编辑会话树标签
keys-pi-app-tree-togglelabeltimestamp = 显示或隐藏标签时间
keys-pi-app-session-togglepath = 显示或隐藏会话路径
keys-pi-app-session-togglesort = 切换会话排序方式
keys-pi-app-session-rename = 重命名会话
keys-pi-app-session-delete = 删除会话
keys-pi-app-session-deletenoninvasive = 搜索框为空时删除会话
keys-pi-app-models-save = 保存所选模型
keys-pi-app-models-enableall = 启用全部模型
keys-pi-app-models-clearall = 清空模型选择
keys-pi-app-models-toggleprovider = 切换此提供商的所有模型
keys-pi-app-models-reorderup = 将模型上移
keys-pi-app-models-reorderdown = 将模型下移
keys-pi-app-tree-filter-default = 会话树恢复默认视图
keys-pi-app-tree-filter-notools = 会话树隐藏工具结果
keys-pi-app-tree-filter-useronly = 会话树只看我的消息
keys-pi-app-tree-filter-labeledonly = 会话树只看带标签的记录
keys-pi-app-tree-filter-all = 会话树显示全部记录
keys-pi-app-tree-filter-cycleforward = 切到下一种会话树筛选
keys-pi-app-tree-filter-cyclebackward = 切到上一种会话树筛选
scope-count = 已选 { $count } 个
scope-help = 按选择顺序轮换。应用后会重载当前会话。
scope-once = 仅本次会话
scope-save = 保存为默认
scope-clear = 清空选择
scope-offline = 另有 { $count } 项暂不可用，清空或全选会替换原列表。
scope-override = 当前启动参数指定了模型，其他会话仍优先使用启动参数。
scope-unavailable = 没有可用的模型，请检查模型与账户设置。
trust-project = 项目目录
trust-default = 没有已保存的决定，沿用 Pi 的默认策略
trust-allowed = 已信任 · { $path }
trust-denied = 未信任 · { $path }
trust-about = 信任后，Pi 可以加载项目设置、安装项目包并运行项目扩展。
trust-saved = 已保存。重载会话后生效。
trust-allow = 信任此项目
trust-parent = 信任父目录
trust-deny = 不信任此项目
trust-inherit = 清除此项目的决定
trust-applies = 生效范围
trust-parent-note = 将信任父目录及没有单独决定的子目录，允许执行其中的项目扩展。当前项目会改为继承。
trust-deny-note = 重载后，Pi 将忽略需要信任的项目资源。
trust-reset-note = 清除后将继承上级目录的决定或 Pi 的默认策略，可能允许执行项目扩展。
trust-invalid = 无法安全读取信任范围。请检查目录和信任记录。
import-choose = 选择 JSONL 文件
import-destination = 保存位置
import-file = 会话文件
import-help = 导入后在新标签打开，保留当前会话。请核对文件来源和项目目录。
import-info = { $count } 条消息 · 会话 ID { $id }
import-invalid = 文件不是受支持的 Pi JSONL 会话，或会话记录不完整。
import-missing = 原目录不可用，将在当前项目中打开。原目录为 { $path }
import-name-conflict = 同名文件过多。请先重命名要导入的文件。
import-open = 导入并打开
import-read-error = 无法读取会话文件，请检查路径和访问权限。
import-size = 请选择不超过 128 MiB 的本地 JSONL 文件。
share-session = 当前会话
share-select = 选择分享位置
share-radius = 将当前对话分支上传到 Radius，你所在的组织可以查看。
share-gist = 将完整会话和分支作为非公开 Gist 上传到 GitHub。持有链接的人都能查看。
share-private = 记录包含你的消息、模型回复和工具结果，可能含文件内容及私人信息。
share-review = 核对分享内容
share-now = 确认上传并分享
share-result = 分享链接已生成
share-failed = 分享未完成，请检查目标账户和网络。
share-login-github = GitHub Gist 需要已登录的 GitHub CLI。
share-login-radius = 请先在“模型与账户”中登录 Radius。
bug-description = 问题描述
bug-long = 描述过长，请缩短后重试。
bug-none = 不附对话
bug-none-note = 不附消息正文、工具输出和报错原文。问题描述会原样保留。
bug-privacy = 报告包含 Pi 版本、系统、模型信息、部分设置和当前分支的错误统计。
bug-receiver = Pi 开发团队 · radius.pi.dev · 非公开
bug-result = 反馈已提交，报告编号如下
bug-save-now = 确认保存 ZIP
bug-saved = 报告已保存到本机，未上传给开发团队
bug-send-now = 确认提交反馈
bug-session = 附当前分支
bug-summary = 附模型摘要
bug-summary-note = 生成摘要会把对话发给当前模型提供商，可能产生费用。即使只保存 ZIP 也会调用模型。
bug-target = 报告去向
bug-upload = 提交给 Pi…
bug-zip = 导出到本机…
slash-reload = 重载当前项目的 Pi 会话和资源
slash-clear-queue = 清空队列
slash-next-model = 切换到下一模型
slash-next-thinking = 切换到下一思考等级
slash-bash = 确认后在项目目录运行命令
slash-command = <命令>
slash-quit = 关闭当前会话
terminal-only = /{ $name } 需要在 Pi 终端中使用
terminal-guide = 打开终端后输入 /{ $name }。退出终端即可回到当前会话。
terminal-in-use = 此会话已转到 Pi 终端，退出终端后自动恢复
pi-reconnecting = 正在重新连接 Pi…
pi-stop-failed = 未能确认原 Pi 已退出。请检查原进程后再重载会话。
terminal-mcp = 查看 MCP 连接状态，或在 Pi 终端中管理服务
terminal-mcp-status = 查看连接状态
terminal-unavailable = 请在会话空闲且可保存时打开终端，启动参数不能指定其他会话或输出模式。
terminal-open-failed = Pi 终端未正常启动或退出，请检查终端安装和项目目录。
thinking-unavailable = 当前模型不支持思考等级 { $level }，请从列表中选择。
chat-export-confirm = 将会话保存为 HTML，已有文件将被覆盖
chat-bash-wait = 请在会话空闲时输入完整命令
chat-bash-context = 运行这条命令并将结果加入模型上下文？
chat-bash-local = 运行这条命令并从模型上下文中排除结果？
chat-command-confirm = 确认执行
chat-command-changed = 会话状态已变化，未执行操作
chat-bash-private = bash · 不加入上下文
chat-bash-running = 正在运行命令
chat-wait-retry = 等待重试
chat-unknown-ui = 当前薄壳暂不支持 Pi 的 { $name } 交互，请在终端中使用。
chat-follow-up = 下一轮处理
chat-follow-placeholder = 等当前任务结束后再处理…
chat-queue-now = 补充
chat-queue-next = 排队
chat-queue-tip = 切换补充或排队，快捷键直接排到下一轮
queue-count = 待补充 { $steer } · 下一轮 { $follow }
queue-empty = 队列为空
queue-removed = 已移出队列 { $count } 条
queue-unsent = 已从队列撤回
slash-source-extension = 扩展
slash-source-prompt = 提示词
slash-source-skill = 技能
# What a command takes after its name: square brackets when it also runs
# without it.
slash-arguments-instructions = [说明]
slash-arguments-provider = [提供商]
slash-arguments-name = <名称>
slash-compact = 总结较早的历史，腾出上下文
slash-tree = 浏览会话树并跳到其他位置
slash-fork = 从你的某条消息分叉出新会话（会打开会话树）
slash-clone = 把这个会话复制为新会话
slash-model = 切换模型
slash-login = 让 pi 登录模型提供商
slash-logout = 让 pi 退出模型提供商
slash-new = 新建会话
slash-name = 重命名这个会话
slash-session = 显示会话信息、用量和费用
slash-copy = 复制最后一条回答
slash-export = 把会话导出为 HTML

## Chat: a question from pi or a plugin

# In the message field while a question waits for typed text.
dialog-answer-placeholder = 在这里回答我…
dialog-yes = 是
dialog-no = 否
dialog-answer-below = 在下方回答，原来的草稿会保留
dialog-empty-answer = （空回答）
dialog-cancelled = 已取消
dialog-closed = 已不再等待回答
# What the keys under a question do: "↑↓ choose", "Enter answer", "Esc cancel".
dialog-key-choose = 选择
dialog-key-answer = 回答
dialog-key-send = 发送
dialog-key-cancel = 取消
dialog-or-type = 也可以在下方输入编号或自己的回答
dialog-pi-is-asking = 我想确认一下
dialog-pi-asked = 刚才的问题

## Chat: the full output of a command

log-output = 输出
log-arguments = 调用参数
log-extension = 扩展状态详情
log-extension-limit = 扩展状态项过多或标识无效，部分未显示。
log-details = 附加数据
log-exit = 退出码 { $code }
log-cancelled = 已取消
log-done = 已完成
log-failed = 失败
log-untrusted-path = 仅自动打开 Pi 生成的本地临时日志。
log-skipped-bytes = 保留了最新的输出，前面省略了 { $count } 字节。
log-lines = { $count } 行
log-loading = 正在加载完整日志…
log-file-gone = 完整日志已不存在（{ $error }）；这里是 pi 返回的内容。
log-showing-the-end = 显示最后 16 MB；日志文件中还有 { $megabytes } MB。
log-live = 实时：最新的输出（pi 最多发送 2000 行或 50 KB）。命令结束后，完整日志会在这里打开。
log-cut-and-gone = pi 截断了这段输出，而完整日志文件已不存在。
log-no-output-yet = 还没有输出…
log-no-output = 没有输出。
log-copy-the-log = 复制日志
log-open-in-editor = 在编辑器中打开
log-close = 关闭

## Chat: links to other sessions in a tool call

# A short reason next to a link that cannot be opened, then the long one for
# its tooltip.
link-file-not-found = 找不到文件
link-file-not-found-long = { $file } 不存在。
link-unreadable = 无法读取
link-unreadable-long = 无法读取 { $file }：{ $error }。
link-not-a-session = 不是 pi 会话
link-not-a-session-long = { $file } 不是 pi 的会话文件。

## Plugins

plugin-show = 显示
plugin-hide = 隐藏
plugin-cancel = 取消
# What the keys under a plugin's question do: "Enter submit", "Esc cancel".
plugin-key-submit = 提交
plugin-key-next = 下一步
plugin-key-cancel = 取消
plugin-key-move = 移动
plugin-key-toggle = 切换
plugin-key-pick = 选择
# Under a field for a secret such as an API key.
plugin-secret-note = 只会交给插件，不会发给模型，也不会出现在聊天中
plugin-next = 下一步
plugin-back = 上一步
# On a view a plugin draws in a tool call, such as a game.
plugin-playing-elsewhere = 正在较新的消息中运行
plugin-release-keyboard = 按 Esc 释放键盘
plugin-click-to-play = 点按开始
plugin-starting = 正在启动 { $title }…
plugin-type-your-answer = 输入你的回答
plugin-other = 其他
plugin-already-loaded = 插件 { $id } 已加载；已跳过 { $folder } 中的副本。
plugin-not-loaded = 未加载的插件：{ $errors }
plugin-input = 输入
plugin-secret-placeholder = 粘贴或输入内容
plugin-submit = 提交
plugin-unavailable = 插件“{ $name }”不可用：{ $error }
plugin-no-messages = 插件“{ $name }”不接受消息：{ $error }
plugin-could-not-start = 无法启动插件“{ $name }”：{ $error }
plugin-stopped = 插件“{ $name }”因出错而停止。{ $details }

## Search in sessions

search-placeholder = 搜索会话…
search-match-case = 区分大小写
search-match-whole-words = 全词匹配
search-use-regular-expression = 使用正则表达式
search-invalid-regular-expression = 正则表达式无效：{ $error }
search-about = 搜索侧边栏中所有项目的会话里你写的内容和 pi 的回答。不搜索工具输出。
search-no-matches = 没有匹配项
# { $matches } and { $sessions } are numbers that pick the form; { $shown } is
# { $matches } written for reading: "1,204".
search-found = 在 { $sessions } 个会话中找到 { $shown } 处匹配
# { $found } is the text above.
search-found-truncated = { $found }。已在 { $limit } 处停止：请缩小搜索范围以查看其余结果
search-matches = { $shown } 处匹配
search-searching = 正在搜索
search-more-lines = 这个会话中还有其他匹配的行；打开它即可查看。
# The title of the search.
search-title = 搜索会话
search-close-search = 关闭搜索
search-regex-too-big = 正则表达式过大
search-untitled-session = 未命名会话

## The Changes panel

changes-modified = 已修改
changes-added = 已添加
changes-deleted = 已删除
changes-renamed = 已重命名
changes-untracked = 未跟踪
changes-renamed-from = 由 { $path } 重命名
# Above the list: "3 files  +12 −4".
changes-files = { $count } 个文件
changes-more-lines = 还有 { $count } 行未显示
changes-binary-file = 二进制文件
changes-no-text-changes = 没有文本更改
changes-no-session = 打开一个会话，即可查看其项目的更改。
changes-reading-git-diff = 正在读取 git diff…
changes-not-a-repository = 这个项目不是 git 仓库。
changes-git-diff-failed = git diff 失败：{ $error }
changes-none = 与 HEAD 相比没有更改。
changes-title = 工作区与 HEAD 的差异
changes-refresh = 刷新
changes-could-not-run-git = 无法运行 git：{ $error }
changes-git-exited-with = git 已退出：{ $status }

## The Files panel

files-reveal-in-finder = 在访达中显示
files-show-in-file-manager = 在文件管理器中显示
files-no-session = 打开一个会话，即可查看其项目的文件。
files-could-not-read = 无法读取文件夹：{ $error }
files-empty = 这个文件夹是空的。
files-refresh = 刷新
files-open-in-editor = 在编辑器中打开
files-add-to-message = 添加到消息
files-copy-relative-path = 复制相对路径

## Settings

settings-no-such-theme = 主题文件夹中没有主题“{ $name }”；改为跟随系统外观。
settings-could-not-save = 无法保存：{ $error }
settings-not-an-object = 文件必须包含一个 JSON 对象
settings-theme-file-empty = "themes" 中没有主题
settings-theme-needs-background = 需要 "background" 颜色（或 "style": {"{"}"editor.background"{"}"}）
# A value typed into a setting of a plugin. { $setting } is its title.
settings-does-not-fit = “{ $text }”不符合“{ $setting }”的要求。
settings-theme-not-loaded = 主题未加载：{ $error }
settings-width-standard = 标准
settings-width-wide = 宽
settings-width-full = 全宽
settings-new-theme = 新建主题
settings-could-not-create-a-theme = 无法创建主题：{ $error }
settings-open-the-themes-folder = 打开主题文件夹
# The buttons around a text size.
settings-smaller = 缩小
settings-larger = 放大
settings-title = 设置
settings-about = 保存在 { $file }。一切以这个文件为准：可以手动编辑，也可以让智能体修改，保存后应用会立即生效。
settings-open-settings-json = 打开 settings.json
settings-file-unreadable = 无法读取 settings.json，继续使用之前的设置：{ $error }
settings-model-providers = 模型提供商
settings-language = 语言
settings-language-about = 界面语言。“跟随系统”会使用设备的语言。pi 和模型输出的内容不会被翻译。
# The first choice of the language: follow the system.
settings-language-system = 跟随系统
settings-your-languages = 自定义语言
settings-your-languages-about = { $folder } 中的 Fluent 文件。以新语言命名的文件（例如 de.ftl）会添加该语言；以上面某种语言命名的文件会修改它的文本。保存后立即生效。
settings-new-language = 新建语言
settings-could-not-create-a-language = 无法创建语言文件：{ $error }
settings-open-the-languages-folder = 打开语言文件夹
settings-appearance = 外观
settings-theme-palette = 主题配色
settings-theme-palette-about = 界面和代码的内置配色。
settings-theme-mode = 主题模式
settings-mode-system = 跟随系统
settings-mode-light = 浅色
settings-mode-dark = 深色
settings-theme-mode-about = “跟随系统”会使用设备的浅色或深色外观。
settings-your-themes = 自定义主题
settings-your-themes-about = { $folder } 中的 JSON 文件。六种颜色就够了；Zed 主题也能用。保存后立即生效。
settings-chat-width = 聊天宽度
settings-chat-width-about = 消息和消息框最宽 { $width } px。其他宽度可以在 settings.json 中设置。
settings-chat-width-full-about = 消息和消息框占满整个窗口宽度。
settings-fonts = 字体
settings-interface-font = 界面字体
settings-interface-font-about = 整个界面使用的字体。".SystemUIFont" 表示系统字体。
settings-message-size = 消息字号
settings-message-size-about = 你的消息和智能体回答的文字大小。
settings-code-font = 代码字体
settings-code-font-about = 代码块、工具输出和行内代码使用的字体。
settings-code-size = 代码字号
settings-code-size-about = 代码块和工具输出的文字大小。

## Settings: logging pi in to a model provider

login-filter-placeholder = 查找提供商…
login-pi-is-not-ready-yet = pi 还没准备好。
login-your-answer = 你的回答
login-could-not-start-pi = 无法启动 pi：{ $error }
login-done = pi 现在可以使用 { $provider } 了。
login-done-reloaded = pi 现在可以使用 { $provider } 了。已重新加载打开的会话。
login-done-reload-later = 已登录 { $provider }。请在任务结束后重载仍在运行的会话。
login-could-not-answer-pi = 无法回复 pi：{ $error }
login-logged-out = 已退出 { $provider }。重载已有会话后生效。
login-about = 选择提供商，用账户或 API 密钥登录。Pi 将凭据保存在 { $file }。
login-asking-pi-about-providers = 正在向 pi 查询提供商
login-could-not-list-providers = 无法列出提供商：{ $error }
# How a provider that is ready got its credentials.
login-how-account = 账号
login-how-api-key = API 密钥
login-how-stored = 已保存的凭据
login-how-environment = 环境变量或 models.json
login-no-provider-yet = pi 还没有配置任何提供商。
login-ready = 已连接
# Before the row of provider buttons.
login-log-in-to = 添加账户
login-more-providers = 展开其余 { $count } 个
login-fewer-providers = 收起列表
login-confirm-logout = 退出 { $provider } 的登录？
login-no-provider-matches = 没有匹配的提供商。这里列出的是 pi 能登录的提供商。
login-logging-in-to = 正在登录 { $provider }
login-logged-in-to = 已登录 { $provider }
login-cancelled = 已取消登录 { $provider }
login-did-not-finish = 登录 { $provider } 未完成
login-open-in-the-browser = 在浏览器中打开
login-log-out = 退出登录
login-send = 发送
login-use-an-api-key-instead = 改用 API 密钥
login-cancel = 取消
login-close = 关闭
login-could-not-run-pi = 无法运行 pi：{ $error }
login-no-provider-list = pi 没有列出提供商
login-refresh = 刷新
login-no-stored-account = Pi 未保存该账户，请检查环境变量或 models.json。
login-models-unavailable = 部分模型状态无法确认，可以刷新或直接登录。
login-logout-failed = pi auth logout 失败

## pi's version, and updates of pi and its extensions

piup-not-tested-chip = Pi { $version } · 未测试
piup-not-tested-tooltip = 已测试到 Pi { $major }.{ $minor }.x，当前版本超出测试范围
piup-works = 只更新 Pi 内核，保留已安装的扩展
piup-not-tested = 此版本超出已测试范围，最高已测试到 { $major }.{ $minor }.x
piup-too-new = 本应用支持 pi { $major }.x。请先更新 iqpi，或等待支持 pi { $latest } 的版本。
piup-title = Pi 内核更新
piup-fallback = pi.dev 暂时无法连接，版本信息来自 npm 上的 Pi 官方包
piup-show-new = 查看 { $count } 个新增显示选项
piup-from-schema = 来自本机 Pi { $version }，重载后生效
pi-cfg-conflict = { $field } 的配置结构已变化，原内容已保留。请打开配置查看。
piup-local-only = 自动检测本机版本变化
piup-local-check = 核对本机版本
piup-done-pending = { $label } 已更新。任务结束后会自动切换，未保存的会话保留原版本。
chat-unknown-command = 当前会话未加载 /{ $name }。试试 /reload 或 /terminal。要作为普通消息发送，请在前面加上说明。
piup-local-change = { $name } 已从 { $from } 切换到 { $to }
piup-ahead = 本机版本高于官方稳定版 { $version }
piup-offline-mode = Pi 处于离线模式，已暂停联网检查
piup-details = 版本详情
piup-fold = 收起详情
piup-manual = 手动检查更新
piup-frequency = 启动时及每 6 小时检查一次，安装前由你确认
piup-now = 刚刚检查过
piup-minutes = { $minutes } 分钟前检查过
piup-retry-later = 稍后会重新检查版本，安装仍需你确认
piup-remind-on = 更新提醒已开启
piup-remind-off = 更新提醒已关闭
piup-environment = 当前启动配置已禁用自动联网检查
piup-pending = 还有 { $count } 个会话使用原版本
piup-pending-help = 忙碌的会话结束后自动切换，未保存的会话继续使用原版本。
piup-compat-check = 接口有变化，请查看详情
piup-new-count = 发现 { $count } 项新内容
piup-runtime = 当前会话 · Pi { $version } · 动态命令 { $count } 个
piup-runtime-unknown = 当前会话 · Pi { $version } · 命令列表尚未就绪
piup-local-docs = 本机版本说明 · { $rpc } 个 RPC 命令 · { $ui } 类扩展交互 · { $terminal } 个终端命令 · { $fields } 个配置字段
piup-no-docs = 此安装未附完整接口说明，仅显示运行时状态。
piup-new = 本机版本新增 · { $names }
piup-missing = 本机说明中未找到 · { $names }
piup-sync-help = 重载会话会刷新模型、技能和扩展命令。新增接口和专用控件需要单独适配。
piup-models = 模型目录
piup-model-refresh = 更新模型目录
piup-model-refreshing = 正在更新模型目录
piup-changelog = 更新日志
piup-terminal = 打开 Pi 终端
piup-current = 已是最新版本
piup-manual-hint = 只更新当前 Pi，扩展保持不变
piup-no-curl = 找不到 curl，无法检查 Pi 更新
piup-network-error = 无法连接 Pi 版本服务，请检查网络后重试
piup-offline = Pi 处于离线模式，无法联网检查
piup-invalid-response = Pi 版本信息无效，未执行更新
piup-release-changed = Pi 安装或发布版本有变化，请重新检查
piup-verify-failed = 预期版本 { $expected }，实际检测到 { $actual }，请检查 Pi 安装路径
piup-verify-unreadable = 无法核对 Pi 版本，请检查安装后重试
piup-command-failed = Pi 更新命令失败或超时，请检查网络和安装权限后重试
pi-cfg-invalid-number = { $field } 的数值无效，已恢复原值
piup-update-pi = 更新 Pi
piup-updating-pi-to = 正在更新 Pi 至 { $latest }
piup-check-for-app-updates = 检查应用更新
piup-updating-package = 正在更新 { $package }
piup-update = 更新
piup-extension-updates = 扩展更新
# After an update. { $label } is one of the "Updating …" texts above.
piup-done = { $label } 更新完成
piup-done-reloaded = { $label } 更新完成，已重载空闲会话
# Some sessions were reloaded; these were not, because pi is working in them.
piup-done-reload = { $label } 更新完成。请在任务结束后重载仍在运行的会话。
piup-failed = { $label } 更新失败，{ $error }
# In the title bar, when extensions have updates.
piup-extensions = { $count } 个扩展
piup-update-all = 全部更新（{ $count }）
piup-updating-extensions = 正在更新 { $count } 个扩展

## Running pi

pi-not-found = 找不到 pi。请安装 pi，或在 PI_EXECUTABLE 中设置它的路径。
pi-version-unreadable = 无法读取 { $program } 的版本：{ $details }
pi-too-old = 已安装的 pi { $version }（{ $program }）太旧：本应用需要 pi { $needed } 或更高版本。请更新 pi，然后重新打开应用。
pi-too-new = 已安装的 pi { $version }（{ $program }）是新的大版本：本应用支持 pi { $major }.x。请检查应用更新。
# A setup names a pi that is not there.
pi-no-such-file = 没有这个文件
pi-could-not-run-pi = 无法运行 pi：{ $error }
pi-update-failed = pi update 失败
pi-unexpected-output = 意外的输出 `{ $output }`
pi-exited-with = 已退出：{ $status }
pi-timed-out = 超时且无法停止：{ $error }
pi-no-answer = { $seconds } 秒内没有响应
pi-exited-before-rename = pi 在重命名会话之前就退出了
pi-rename-failed = 重命名失败
pi-process-stopped = 进程已停止
pi-process-no-input = 进程不接受输入

## Updating the app

update-not-in-dev-build = 更新只在已安装的应用中可用，开发版本不支持
update-download-gone = 已下载的更新不见了；将重新下载
update-could-not-restart = 无法重启以更新：{ $error }
update-app-not-found = 找不到要重新启动的应用：{ $error }
update-could-not-relaunch = 无法重新启动：{ $error }；请再次打开应用
update-unexpected-answer = GitHub 返回了意外的内容：{ $error }
update-could-not-run-curl = 无法运行 curl：{ $error }
update-github-did-not-answer = GitHub 没有响应：{ $error }
update-no-home = 没有主目录
update-no-app-inside = 下载的文件中没有应用
update-wrong-app = 下载的不是 iqpi { $version }（{ $identifier } { $found }）
update-cannot-write-move = 无法写入应用所在的 { $folder }（{ $error }）；请把应用移到有写入权限的文件夹
update-app-does-not-run = 下载的应用无法运行：{ $error }
update-wrong-version = 下载的不是 iqpi { $version }（{ $found }）
update-cannot-write = 无法写入应用所在的 { $folder }（{ $error }）
update-could-not-replace = 无法替换应用：{ $error }
update-could-not-install = 无法安装更新：{ $error }
update-app-has-no-name = 应用没有名称
update-missing-key = 下载的应用中没有 { $key }

## Deleting a session file

trash-failed = 无法把文件移到回收站
trash-failed-recycle-bin = 无法把文件移到回收站
trash-no-tool = 找不到回收站工具（请安装 gio、kioclient 或 trash-cli）

## Dates and durations

# { $month } is a number from 1 to 12.
month-short = { $month } 月
# When a message was sent: "12 Nov 14:05", "12 Nov 2025 14:05" and, in the
# tooltip, "12 Nov 2025, 14:05:09".
time-this-year = { month-short } { $day } 日 { $time }
time-other-year = { $year } 年 { month-short } { $day } 日 { $time }
time-full = { $year } 年 { month-short } { $day } 日 { $time }
# How long ago a session was used, next to it in the sidebar: "now", "5m",
# "2h", "3d". Keep it short.
age-now = 刚刚
age-minutes = { $count }分钟
age-hours = { $count }小时
age-days = { $count }天
# How long a tool ran: "850 ms", "4.2 s", "3 m 05 s".
duration-ms = { $ms } 毫秒
duration-s = { $seconds } 秒
duration-m-s = { $minutes } 分 { $seconds } 秒
# The time left until a limit resets or the prompt cache expires.
until-under-a-minute = 不到 1 分钟
until-minutes = { $minutes } 分钟
until-hours = { $hours } 小时 { $minutes } 分钟
until-days = { $days } 天 { $hours } 小时
# The limits of a subscription plan.
limit-weekly = 每周限额
limit-daily = 每日限额
limit-hours = { $hours } 小时限额
limit-minutes = { $minutes } 分钟限额

## pi setups: a pi of its own for a project

setups-not-a-list = "pi_setups" 必须是配置列表。
setups-no-name = "pi_setups" 中的第 { $number } 个配置没有 "name"，已跳过。
setups-duplicate = 有两个名为“{ $name }”的配置；已跳过第二个。
setups-project-twice = { $project } 同时列在配置“{ $first }”和“{ $second }”中；它使用“{ $first }”。
# pi is working in these projects, so their sessions were not restarted.
setups-reload-to-apply = 这些项目的 pi 配置已更改：{ $projects }。请在 pi 完成后重新加载项目的会话（⌘⇧R），它们才会用上。
# The section of Settings.
setups-title = 启动配置
setups-about = 为不同项目指定 Pi 程序和配置目录。每个目录有独立的账户、设置和扩展。环境变量和启动参数可在 settings.json 中调整。
# The pi found on the system, with its own agent folder.
setups-default = 默认
# The menu of a project in the sidebar.
setups-menu-title = 此项目运行于
setups-manage = 管理配置…
setups-new = 新建配置
# The name a new setup gets.
setups-new-name = 配置 { $number }
setups-remove = 删除配置
setups-field-name = 名称
setups-field-agent-dir = 代理文件夹
setups-field-pi = pi
# Shown in the empty pi field of a setup.
setups-field-pi-placeholder = 系统中找到的 pi
setups-projects = { $count } 个项目
# A setup also sets environment variables and arguments in settings.json.
setups-extras = 变量：{ $variables }，参数：{ $arguments }
# Above the list of model providers: whose accounts they are.
setups-providers-of = 账号所属配置

# 壁纸
wallpaper-title = 壁纸
wallpaper-mode = 背景模式
wallpaper-mode-about = 切换背景会保留图库和轮换设置
wallpaper-mode-normal = 跟随主题
wallpaper-mode-wallpaper = 壁纸
wallpaper-mode-black = 纯黑
wallpaper-sources = 壁纸来源
wallpaper-sources-about = 直接读取本地 PNG、JPEG、WebP，单张不超过 16 MB
wallpaper-connect-folder = 添加文件夹
wallpaper-add-image = 添加图片
wallpaper-refresh = 刷新
wallpaper-next = 下一张
wallpaper-folder-missing = 文件夹不可用
wallpaper-folder-count = { $count } 张图片
wallpaper-disconnect = 断开
wallpaper-fit = 显示方式
wallpaper-fit-about = 选择图片在窗口中的显示范围
wallpaper-fit-cover = 铺满裁剪
wallpaper-fit-contain = 完整显示
wallpaper-fit-stretch = 拉伸填满
wallpaper-glass-transparency = 玻璃透明度
wallpaper-glass-transparency-about = 向右拖动可透出更多壁纸。最高档仍会保留文字对比度。
wallpaper-glass-blur = 模糊程度
wallpaper-glass-blur-about = 0% 显示清晰壁纸。向右拖动，让玻璃下的细节更柔和。
wallpaper-glass-reset = 重置玻璃
wallpaper-glass-reset-about = 将透明度和模糊程度恢复为 50%，保留背景压暗值。
wallpaper-dim = 默认压暗
wallpaper-dim-about = 未单独设置的壁纸使用此值，0% 为原图亮度，95% 最暗
wallpaper-dim-image = 单独压暗
wallpaper-dim-current = 为「{ $name }」单独保存压暗值，关闭后跟随默认值
wallpaper-dim-uniform = 全部统一
wallpaper-dim-uniform-about = 所有壁纸暂时使用默认压暗，关闭后恢复单图设置
wallpaper-dim-locked = 关闭“全部统一”即可单独调节这张壁纸
wallpaper-dim-using-default = 统一 { $percent }%
wallpaper-rotation = 自动轮换
wallpaper-rotation-about = 使用壁纸时，按间隔切换到下一张
wallpaper-on = 开启
wallpaper-off = 关闭
wallpaper-minutes = { $count } 分钟
wallpaper-accent = 强调色
wallpaper-accent-about = 从壁纸取色，或沿用当前主题色
wallpaper-accent-wallpaper = 跟随壁纸
wallpaper-accent-theme = 跟随主题
wallpaper-empty = 连接图片文件夹，或添加单张壁纸。原图保留在原位置。
wallpaper-library-count = 共 { $count } 张壁纸
wallpaper-prev-page = 上一页
wallpaper-next-page = 下一页
wallpaper-active-badge = 使用中
wallpaper-too-many-folders = 最多同时连接 { $max } 个壁纸文件夹。
wallpaper-file-too-large = 图片超过 16 MB 大小限制。
wallpaper-unreadable = 无法读取图片「{ $name }」，请选择其他图片
wallpaper-pixel-limit = 图片分辨率过高，请选择尺寸更小的图片
wallpaper-invalid-source = 请选择可读取的文件夹，或不超过 16 MB 的 PNG、JPEG、WebP 图片
wallpaper-too-many-images = 图库最多可添加 { $max } 张图片
wallpaper-preview = 压暗 { $percent }%
wallpaper-scanning = 正在读取图库…

# 折叠设置分区
settings-sec-wallpaper = 壁纸与背景
settings-sec-pi-engine = Pi 引擎
settings-sec-pi-plugins = Pi 扩展
settings-sec-models = 模型与账户
settings-sec-appearance = 外观与字体
settings-sec-language = 语言与其他

# Pi 引擎设置与插件管理
pi-scope-terminal = 终端 Pi 配置
pi-cfg-no-path = 未能定位 Pi 配置目录。
pi-cfg-locked = Pi 配置正在使用中，请稍后重试。
pi-cfg-open-json = 打开配置
pi-cfg-sync-to-terminal = 同步到终端 Pi
pi-cfg-sync-profile = 同步到 { $name }
pi-cfg-synced = 已将 Pi 常用偏好同步至「{ $target }」。
pi-cfg-reload-sessions = 重载会话
pi-cfg-target-path = { $path } · 保存后重载会话生效

pi-sub-model = 模型与思考
pi-sub-tools = 工具与交互
pi-sub-sessions = 上下文与压缩
pi-sub-terminal = 终端与显示
pi-sub-network = 网络与重试
pi-sub-shell = Shell 与其他
pi-sub-extras = 更多选项
pi-extra-auto = 自动
pi-extra-default = 默认
pi-extra-notice = 显示缓存预热费用
pi-extra-tree = 终端会话树筛选
pi-extra-tree-tools = 隐藏工具
pi-extra-tree-user = 仅我的消息
pi-extra-tree-label = 仅已标记
pi-extra-shrink = 终端内容缩短时清除空行
pi-extra-links = 终端超链接
pi-extra-color = 终端真彩色
pi-extra-protocol = 终端图片协议
pi-extra-indent = 终端代码缩进（空格）
pi-extra-models = 轮换模型（逗号分隔）
pi-extra-budget = 思考预算 · { $level }（Token）
pi-extra-theme = 终端主题
pi-extra-images = 终端图片宽度（字符）
pi-extra-scroll = 全屏滚轮行数（1–100）
pi-extra-timeout = 提供商请求超时（毫秒）
pi-extra-retries = 提供商重试次数
pi-extra-delay = 提供商最大重试等待（毫秒）

pi-opt-streaming = 仅运行时
pi-opt-idle = 运行+空闲
pi-opt-one-at-a-time = 逐条发送
pi-opt-all = 合并发送
pi-opt-ask = 每次询问
pi-opt-always = 始终信任
pi-opt-never = 从不信任
pi-opt-header-only = 仅保留标题

pi-s-default-provider = 默认供应商
pi-s-default-provider-desc = 启动默认模型供应商（留空自动选择）。
pi-s-default-model = 默认模型
pi-s-default-model-desc = 启动默认模型 ID（留空自动选择）。
pi-s-thinking-level = 默认思考深度
pi-s-thinking-level-desc = 新会话启动时的思考强度。
pi-s-hide-thinking = 隐藏思考过程
pi-s-hide-thinking-desc = 在对话记录中隐藏模型思考块。
pi-s-cache-warming = 提示词缓存预热
pi-s-cache-warming-desc = 运行中或空闲 30 分钟内保持供应商缓存温热。
pi-s-notice-cache-misses = 缓存未命中提醒
pi-s-notice-cache-misses-desc = 提示词缓存重新计费时显示提醒。
pi-s-notice-compaction = 压缩费用提醒
pi-s-notice-compaction-desc = 显示上下文压缩和摘要消耗。
pi-s-notice-reasoning-drops = 推理丢弃提醒
pi-s-notice-reasoning-drops-desc = 供应商丢弃推理项时显示提醒。

pi-s-default-tools = 默认启用内置工具
pi-s-default-tools-desc = 勾选 Pi 启动时默认加载的工具（对应 defaultTools）。
pi-s-steering-mode = 运行中插话队列
pi-s-steering-mode-desc = 排队引导消息的投递方式。
pi-s-followup-mode = 追问消息队列
pi-s-followup-mode-desc = 排队后续追问消息的投递方式。
pi-s-project-trust = 项目默认信任策略
pi-s-project-trust-desc = 遇到项目目录内 .pi 配置时的默认信任方式。
pi-s-double-esc = 双击 Esc 动作
pi-s-double-esc-desc = 终端 Pi 空输入框下双击 Esc 的行为。
pi-s-codemode-mode = CodeMode 工具模式
pi-s-codemode-mode-desc = CodeMode 暴露工具的方式（on / only）。
pi-s-codemode-budget = CodeMode 内联预算
pi-s-codemode-budget-desc = 工具声明占用的 Token 预算（0 为默认）。

pi-s-compaction-enabled = 自动压缩上下文
pi-s-compaction-enabled-desc = 接近上下文上限时自动摘要早期对话。
pi-s-compaction-reserve = 压缩触发预留 Token
pi-s-compaction-reserve-desc = 剩余空间低于此值时触发自动压缩（默认 16384）。
pi-s-compaction-keep = 保留近期 Token 数
pi-s-compaction-keep-desc = 压缩时原样保留的最近上下文长度（默认 20000）。
pi-s-branch-reserve = 分支摘要预留 Token
pi-s-branch-reserve-desc = 总结分支历史时预留的 Token 数。
pi-s-branch-skip = 跳过分支摘要提示
pi-s-branch-skip-desc = 切换分支时跳过摘要确认提示。
pi-s-share-dest = 会话分享目标
pi-s-share-dest-desc = 执行 /share 时使用的默认目标（auto / gist / radius）。
pi-s-session-dir = 自定义会话目录
pi-s-session-dir-desc = 覆盖 Pi 保存会话记录的目录路径。
pi-s-external-editor = 外部编辑器命令
pi-s-external-editor-desc = 终端 Pi 调用外部编辑器的命令。

pi-s-tui-mode = 终端界面模式
pi-s-tui-mode-desc = 终端 Pi 使用全屏模式或常规滚动模式。
pi-s-quiet-startup = 静默启动
pi-s-quiet-startup-desc = 隐藏终端 Pi 启动横幅与已加载资源清单。
pi-s-hw-cursor = 使用终端硬件光标
pi-s-hw-cursor-desc = 改善终端内中文输入法光标跟随表现。
pi-s-fs-copy = 全屏选中自动复制
pi-s-fs-copy-desc = 终端全屏模式下划选文字自动复制。
pi-s-fs-scrollbar = 全屏滚动条
pi-s-fs-scrollbar-desc = 终端全屏模式滚动条显示方式。
pi-s-fs-exit = 退出全屏输出
pi-s-fs-exit-desc = 退出全屏终端时打印完整记录或恢复提示。
pi-s-autocomplete-max = 补全候选行数
pi-s-autocomplete-max-desc = 终端自动补全列表最多显示行数（3–20）。
pi-s-editor-pad-x = 编辑器横向留白
pi-s-editor-pad-x-desc = 终端输入框左右字符留白（0–3）。
pi-s-output-pad = 输出区域留白
pi-s-output-pad-desc = 终端对话输出横向留白（0 或 1）。
pi-s-term-images = 终端内联图片
pi-s-term-images-desc = 在支持的终端中内联显示图片。
pi-s-term-progress = 终端标签进度条
pi-s-term-progress-desc = 在终端标签页显示 OSC 9;4 任务进度。
pi-s-img-autoresize = 发送前自动缩放图片
pi-s-img-autoresize-desc = 发给模型前将大图缩放到不超过 2000×2000。
pi-s-img-block = 禁止向模型发图
pi-s-img-block-desc = 开启后阻止所有图片发送给模型。
pi-s-mermaid = Mermaid 图表渲染
pi-s-mermaid-desc = Mermaid 流程图渲染时机（关闭 / 完成后 / 流式）。

pi-s-transport = 网络传输协议
pi-s-transport-desc = 供应商支持多协议时的首选传输方式。
pi-s-http-proxy = HTTP / HTTPS 代理
pi-s-http-proxy-desc = Pi 网络请求使用的代理地址（如 http://127.0.0.1:7897）。
pi-s-http-timeout = HTTP 空闲超时（毫秒）
pi-s-http-timeout-desc = 请求头/体空闲超时（默认 300000，填 0 关闭）。
pi-s-ws-timeout = WebSocket 连接超时（毫秒）
pi-s-ws-timeout-desc = WebSocket 建连超时（默认 15000）。
pi-s-retry-enabled = 故障自动重试
pi-s-retry-enabled-desc = 遇到临时网络或限流错误时自动重试。
pi-s-retry-max = 最大重试次数
pi-s-retry-max-desc = 自动重试上限（默认 3）。
pi-s-retry-base = 重试初始延迟（毫秒）
pi-s-retry-base-desc = 首次指数退避等待时间（默认 2000）。
pi-s-retry-cap = 重试最大延迟（毫秒）
pi-s-retry-cap-desc = 退避等待上限（默认 60000）。

pi-s-shell-path = 自定义 Shell 路径
pi-s-shell-path-desc = 覆盖 Pi 执行命令时使用的 Shell 程序。
pi-s-shell-prefix = Shell 命令前缀
pi-s-shell-prefix-desc = 每次执行 Shell 命令前自动附加的前缀。
pi-s-skill-commands = 技能斜杠命令
pi-s-skill-commands-desc = 将技能注册为 /skill:名称 斜杠命令。
pi-s-collapse-changelog = 精简更新日志
pi-s-collapse-changelog-desc = 将扩展更新日志折叠为单行提示。
pi-s-warn-anthropic = Anthropic 额外用量提醒
pi-s-warn-anthropic-desc = 订阅账号可能触发额外计费时发出提醒。

pi-ext-builtins-title = Pi 官方内置扩展（无需下载，一键开关）
pi-ext-mcp-desc = 官方内置 MCP 服务器管理与工具桥接。
pi-ext-codemode-desc = 脚本化批量调用工具的 CodeMode 扩展。
pi-ext-tool-search-desc = 按需搜索加载工具，降低上下文占用。
pi-ext-llama-desc = 本机 llama.cpp 本地模型集成扩展。

pi-pkg-installed-title = 已安装 Pi 插件包（{ $count }）
pi-pkg-installed-count = 已装 { $count } 个
pi-pkg-update-all = 更新全部
pi-pkg-config = 选择包内资源
pi-pkg-configuring = 正在 Pi 终端中选择资源，退出后刷新
pi-pkg-configured = 已重新读取配置，重载会话后应用资源选择。
pi-pkg-none-installed = 当前环境尚未安装第三方 Pi 插件包。
pi-pkg-filtered-note = 在 settings.json 中使用了自定义资源过滤规则
pi-pkg-uninstall = 干净卸载
pi-pkg-install = 安装
pi-pkg-pick-local = 本地目录
pi-pkg-install-placeholder = 输入 npm:包名、git:github.com/用户/仓库 或本地路径
pi-pkg-empty-source = 请先输入插件包名、Git 地址或选择本地目录。
pi-pkg-invalid-source = 包来源无效，请检查包名、仓库地址或路径。
pi-pkg-command-failed = Pi 未能完成包操作，请检查来源、网络和目录权限。
pi-pkg-installing = 正在安装 { $source }…
pi-pkg-installed = 已安装 { $source }
pi-pkg-removing = 正在卸载 { $source }…
pi-pkg-removed = 已彻底卸载 { $source }
pi-pkg-updating = 正在更新全部已安装插件…
pi-pkg-updated = 所有已安装 Pi 插件均为最新版本。

pi-pkg-gallery-title = 官方 Pi 插件库（直连 pi.dev / npm 官方源）
pi-pkg-search-placeholder = 搜索官方 Pi 插件（如 web、mcp、subagent、memory）…
pi-pkg-search = 搜索
pi-pkg-searching = 正在搜索官方 Pi 插件库…
pi-pkg-gallery-hint = 输入关键词或选择标签后才会联网搜索。安装前请确认来源。
pi-pkg-tag-popular = 热门插件
pi-pkg-tag-web = 联网搜索
pi-pkg-tag-subagent = 子智能体
pi-pkg-tag-memory = 记忆增强

hub-update-available = 发现新版 iqpi { $version }，可在设置中一键更新。
hub-restart-drafts-question = 仍要重启以更新 iqpi 吗？
update-check-app = 检查外壳更新
update-checking = 正在检查 iqpi 外壳更新…
update-download-now = 更新外壳
update-available = GitHub Releases 已有新版 iqpi { $version }。
update-portable-hint = 便携版在线更新只替换程序与许可，保留 data 目录和同级资料。
update-checksum-missing = SHA256SUMS.txt 中缺少 { $asset } 的校验值
update-checksum-mismatch = { $asset } 的 SHA-256 校验未通过
update-source-repo = 更新源：GitHub · { $repo }
update-mirror-title = 外壳更新镜像
update-mirror-about = 可选 HTTPS 下载镜像前缀（如 https://ghfast.top）。仍从直连校验 SHA-256。
update-mirror-clear = 清除
update-mirror-https-only = 镜像地址必须以 https:// 开头
tray-show = 显示 iqpi
tray-hide = 隐藏到托盘
tray-quit = 退出 iqpi
settings-tray-group = 系统托盘
settings-tray-icon = 任务栏托盘图标
settings-tray-icon-about = 在 Windows 任务栏通知区显示 iqpi 托盘图标。
settings-close-to-tray = 关闭时隐藏到托盘
settings-close-to-tray-about = 点窗口关闭按钮时隐藏到托盘，而不是直接退出程序。
settings-performance-group = 内存与性能
settings-idle-hibernate = 空闲会话自动休眠
settings-idle-hibernate-about = 后台会话空闲超时后释放 Pi 进程以节省内存，切回时自动重连且保留记录与草稿。
settings-hibernate-off = 关闭
settings-hibernate-minutes = { $minutes } 分钟
chat-export-formats = 导出仅支持 .html/.htm 或 .jsonl 文件（也可直接输入 /export jsonl 弹窗保存）。
chat-exported = 已导出当前分支至 { $path }
cmd-changelog = Pi 更新日志
changelog-unavailable = 当前 Pi 安装未提供更新日志文件。
changelog-open-file = 用编辑器打开
pi-res-scope-global = 全局配置
pi-res-scope-project = 项目覆盖
pi-res-search-placeholder = 筛选扩展、技能、提示模板或主题…
pi-res-loading = 正在读取包内资源清单…
pi-res-empty = 未找到匹配的包资源。
pi-res-ext = 扩展
pi-res-skill = 技能
pi-res-prompt = 提示
pi-res-theme = 主题
settings-sec-mcp = MCP 服务
slash-mcp = 管理 MCP 服务
mcp-about = 在壳内直接管理全局和项目 MCP 服务、工具暴露模式与 OAuth 登录，无需终端。
mcp-refresh = 探测状态
mcp-add = 新增服务
mcp-empty = 暂未配置任何 MCP 服务。
mcp-scope-global = 全局
mcp-scope-project = 项目
mcp-scope-override = 项目覆盖
mcp-status-connected = 已连接（{ $count } 个工具）
mcp-status-auth = 需要登录
mcp-status-unprobed = 未探测
mcp-login = 登录
mcp-logout = 登出
mcp-remove = 删除服务
mcp-exposure = 暴露模式：
mcp-name = 名称
mcp-command = 命令
mcp-args = 参数
mcp-bearer-env = Bearer 环境变量
mcp-desc = 说明
mcp-desc-placeholder = 可选：向模型说明该服务提供什么能力
mcp-save = 保存
mcp-saved = 已保存 MCP 服务 { $name }
mcp-updated = 已更新 MCP 服务 { $name }
mcp-removed = 已删除 MCP 服务 { $name }
mcp-logged-in = 已登录 MCP 服务 { $name }
mcp-logged-out = 已登出 MCP 服务 { $name }
mcp-auth-failed = MCP 认证命令执行失败。
mcp-invalid-name = 服务名需为 1–64 位字母、数字、'-' 或 '_'。
mcp-invalid-transport = 请填写启动命令或 http:// / https:// 地址。

login-auth-reason = 状态详情：{ $reason }
models-invalid-id = 供应商 ID 需为 1–128 个非空白字符，且不能以 '-' 开头。
models-invalid-url = 基础 URL 必须以 http:// 或 https:// 开头且不含空白字符。
models-invalid-api = 请选择 API 协议。
models-invalid-number = 上下文窗口与最大输出 token 必须为正整数。
models-name-placeholder = 显示名称（可选）
models-saved = 已保存自定义供应商 { $id }
models-removed = 已移除自定义供应商 { $id }
models-custom-title = 自定义供应商与本地端点 (models.json)
models-custom-about = 直接在界面管理 OpenAI 兼容、Anthropic、Gemini、vLLM 或 Ollama 端点。
models-open-file = 打开 models.json
models-add-provider = 新增供应商
models-field-id = 供应商 ID
models-field-name = 显示名称
models-field-api = API 协议
models-field-base-url = 接口地址 Base URL
models-field-api-key = API Key 或 $ENV_VAR
models-field-models = 模型 ID（逗号分隔）
models-field-context = 上下文窗口
models-field-max-tokens = 最大输出 Token
models-flag-reasoning = 支持推理
models-flag-image = 支持图像输入
models-flag-auth-header = 携带 Bearer authHeader
models-custom-empty = models.json 暂无自定义供应商。
slash-llama = 管理本地 llama.cpp 模型
llama-invalid-url = 路由地址必须以 http:// 或 https:// 开头且不含空白字符。
llama-connect-error = 无法连接位于 { $url } 的 llama.cpp 路由服务。
llama-invalid-repo = 请输入不含空格的 owner/repo[:quant] 模型标识。
llama-loaded = 已加载 { $id }
llama-unloaded = 已卸载 { $id }
llama-download-started = 已请求下载 { $repo }
llama-title = 本地模型管理 (llama.cpp Router)
llama-about = 在壳内控制本地 llama.cpp 路由器的模型加载、卸载与 Hugging Face GGUF 拉取 (/llama)。
llama-open = 展开管理
llama-collapse = 收起
llama-loading = 正在查询 llama.cpp 路由…
llama-empty = 当前路由暂未发现 GGUF 模型。
llama-load = 加载
llama-unload = 卸载
llama-download = 下载
llama-gated = 需授权
setups-field-tools = 允许内置工具 (--tools)
setups-field-exclude-tools = 排除工具 (--exclude-tools)
setups-field-append-prompt = 追加系统提示词 (--append-system-prompt)
setups-append-prompt-placeholder = 可选：追加到系统提示词末尾的指令
pi-res-context-title = 已加载上下文文件 (AGENTS.md / CLAUDE.md)
pi-res-context-global = 全局
pi-res-context-project = 项目
assistant-voice-custom = 自定义
assistant-prompt-placeholder = 输入要追加到新建/重载会话的系统提示词…
assistant-prompt-save = 保存
assistant-prompt-reload = 保存并重载会话
assistant-prompt-open-agents = 打开全局 AGENTS.md
assistant-prompt-per-setup = 按启动配置覆盖
close-tray-prompt-title = 隐藏到系统托盘还是直接退出？
close-tray-prompt-about = 选择将 iqpi 保留在 Windows 任务栏托盘后台，还是彻底关闭应用。后续可在“设置”中修改默认行为。
close-tray-hide = 隐藏到托盘
close-tray-always-hide = 始终隐藏到托盘
close-tray-quit = 直接退出
settings-close-behavior = 点击关闭按钮时
settings-close-behavior-about = 启用系统托盘后，决定点右上角关闭时是弹窗询问、直接隐入托盘还是退出。
settings-close-ask = 每次询问
settings-close-tray = 隐藏到托盘
settings-close-quit = 直接退出
settings-wake-hotkey = 全局唤醒 / 隐藏窗口快捷键
settings-wake-hotkey-about = 在任意窗口按下即可呼出或收起 iqpi（如 F3、Ctrl+X、Alt+Space 等）。
settings-hotkey-record = 点击录制
settings-hotkey-recording = 请按下快捷键…（Esc 取消）
settings-hotkey-clear = 清除
settings-hotkey-active = 当前生效的全局快捷键：{ $key }
settings-hotkey-conflict = 系统无法注册 { $key }，可能已被其他软件占用。
settings-hotkey-need-modifier = 普通字符键需搭配 Ctrl、Alt 或 Win 组合使用（F1–F24 可单独设置）。
settings-hotkey-invalid = 不支持的快捷键格式，可输入如 F3、Ctrl+X、Alt+Space。

media-loading = 正在加载图片…
media-load-failed = 图片加载失败：{ $error }
media-retry = 重试
media-open-browser = 浏览器打开
media-copy-image = 复制图片
media-save-image = 另存为…
media-reveal-file = 在文件夹中显示
media-fit = 适应窗口
media-zoom-in = 放大
media-zoom-out = 缩小
media-prev = 上一张
media-next = 下一张

menu-open-link = 打开链接
menu-copy-link = 复制链接地址
menu-reveal-in-folder = 在文件夹中显示

toast-copied = 已复制到剪贴板
toast-link-copied = 链接已复制
toast-image-copied = 图片已复制到剪贴板
toast-image-saved = 图片已保存
toast-image-copy-failed = 复制图片失败：{ $error }
toast-image-save-failed = 保存图片失败：{ $error }
toast-link-not-found = 找不到目标文件：{ $target }
code-lines = { $count } 行
code-preview = 预览
code-wrap = 自动换行
code-scroll = 横向滚动
code-collapse = 收起
code-expand = 展开
code-expand-more = 展开全部 { $count } 行
code-save = 另存为
table-copy-md = 复制 Markdown
table-copy-tsv = 复制 TSV
chat-regenerate = 重新生成回答
chat-jump-bottom = 回到底部
mention-scanning = 正在扫描工作区文件…
mention-empty = 没有匹配的工作区文件
mention-insert = 插入文件路径
snippets-title = 常用提示词
snippets-add = 新建提示词
snippets-empty = 还没有保存任何常用提示词
snippets-name-placeholder = 提示词标题…
snippets-body-placeholder = 要插入的提示词正文…
snippets-save = 保存
snippets-delete = 删除提示词
toast-preview-opened = 已在浏览器中打开预览
toast-file-saved = 已保存到文件
toast-file-save-failed = 保存文件失败：{ $error }
toast-snippet-saved = 已保存常用提示词
toast-snippet-deleted = 已删除常用提示词
tray-new-chat = 新建对话
tray-settings = 设置
notify-done-title = 任务已完成
notify-done-body = { $title } 已完成回复。
notify-failed-title = 任务执行出错
notify-failed-body = { $title } 因错误中断，请查看详情。
notify-waiting-title = 等待你的确认
notify-waiting-body = { $title } 正在等待你的回答或授权。
settings-bg-notify = 后台任务桌面通知
settings-bg-notify-about = 窗口不在前台时，任务完成、出错或需要确认会弹出系统通知并闪烁任务栏。
settings-autostart = 开机自启（静默到托盘）
settings-autostart-about = 登录 Windows 后自动以 --minimized 静默启动 iqpi 到系统托盘。
settings-autostart-portable-only = 仅正式便携版可执行此设置
toast-autostart-enabled = 已开启 Windows 开机自启
toast-autostart-disabled = 已关闭 Windows 开机自启
toast-autostart-failed = 更新开机自启失败：{ $error }
settings-wechat-auto-connect = 随 iqpi 自动保持微信在线
settings-wechat-auto-connect-about = 软件启动或开机自启时自动清理陈旧锁并连接上次微信工作区，后台永不休眠，异常掉线自动重连，软件退出时同步优雅断开。
hub-wechat-reconnecting = 微信会话意外断开，正在自动恢复连接…
hub-wechat-taking-over = 正在从旧会话平滑切换微信连接到当前会话…

chat-export-markdown = 另存此回答为 Markdown
chat-retry-turn = 重试本轮
chat-process-thoughts = 思考
chat-process-subagents = { $count } 个子智能体
chat-status-subagent = 子智能体 { $tool } 正在工作
tool-copied = 已复制
tool-copy-command = 复制命令
tool-copy-output = 复制输出
tool-copy-result = 复制结论
tool-diff-omitted = …… 另有 { $count } 行
tool-tokens = { $tokens } tokens
dialog-status-pending = 等你回答
dialog-status-answered = 已回答
dialog-status-cancelled = 已取消
dialog-status-closed = 已结束
callout-note = 说明
callout-tip = 提示
callout-important = 重要
callout-warning = 警告
callout-caution = 注意风险
md-details = 展开详情
md-copy-latex = 复制 LaTeX
toast-latex-copied = 已复制 LaTeX
find-placeholder = 在当前对话中查找…
find-no-matches = 无匹配
find-prev = 上一个匹配
find-next = 下一个匹配
find-close = 关闭查找
