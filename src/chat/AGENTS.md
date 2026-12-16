# src/chat/
> L2 | Parent: ../AGENTS.md

- `composer.rs` 排布模型和编辑区。选图、粘贴、拖入附件与 `@` 文件引用/常用提示词共用草稿入口。右键打开编辑菜单。
- `submission.rs` 核对图片能力并填入 prompt.images。提交后唤醒侧栏会话。拒收保留草稿。
- `commands.rs` 优先分派本机面板。手动命令与 HTML/JSONL 导出复用窗口内确认框。
- `action_panel.rs` 绑定六项菜单操作、更新日志与命令。按进程和会话隔离异步结果。
- `action_view.rs` 绘制面板、复核和回执。复核按钮独立于正文滚动区。
- `action_lists.rs` 筛选快捷键、标明场景。仅绘制可见行，支持模型多选和排序。
- `action_delivery.rs` 复核文件版本与 Pi 活动分支。回执过期时取消复核。
- `runtime.rs` 配对队列和草稿。拼接手动命令输出。分发追加条目、同目录显示偏好与活跃扩展渠道徽章。
- `selection_menu.rs` 为输出区文本块提供同款磨砂右键菜单（复制、复制整段、全选）。
- `notices.rs` 按会话和消息时间核对预热及摘要计数。遵守 Pi 的提醒开关。只读取缓存、用量和公开诊断字段。
- `terminal.rs` 旧进程退出后才交接。模型重连保留原搜索框。
- `terminal_art.rs` 识别 Unicode 半块二维码并重绘为纯白底矢量像素，保护终端框线/字符画与可点链接。
- `timeline.rs` 映射可见行。折叠轮末条目并保留独立操作。仅在跟随底部时定位新答复首行。
- `transcript.rs` 先确定正文列宽再测量结果和展开的过程。隐藏行不排版。
- `message_actions.rs` 逐条复制与一键重新生成。按轮切换过程。进度条显示工具与一条公开说明。
- `edit.rs` 隔离草稿。分叉后标记父会话，核对图片、正文和活动会话，再重发。
- `dialog.rs` 隔离问答与草稿。新问题替换旧问题时取消旧请求。
- `history.rs` 回放历史和独立工具结果。实时追加与回放共用公开消息、摘要和图像转换。校正工具和队列行号。
- `tool_trace.rs` 汇总工具参数、输出与用量。保留执行事件独有的结构化结果。命令增量计行并保留退出状态。
- `stream.rs` 校正流式文本。按调用编号补全缺失事件。最终消息可修正工具回执。
- `log_viewer.rs` 切换输出、参数和附加数据。扩展状态独立于历史。仅工具输出页读取临时日志。
- `markdown_cache.rs` 按行号复用解析结果和自然宽度。限制行数与文本量。
- `mentions.rs` 扫描工作区文件并提供 `@` 模糊匹配菜单，选中后向编辑器插入相对路径。
- `model_picker.rs` 选模与轮换共用启动时加载的目录。读取 Pi 声明的图片输入能力和缓存读取单价。
- `model_sync.rs` 合并刷新请求与文件变更。保护在途任务、草稿与临时会话。
- `overlays.rs` 在主题弹层绘制斜杠菜单及会话树。
- `plugin_form.rs` 将多项表单问题逐项提交给插件。
- `plugin_prompt.rs` 接受插件向用户发出的单项提问。
- `plugin_view.rs` 在工具消息内渲染插件视图。
- `remote.rs` 校验插件会话命令，复用消息行并关联 RPC 回应。插件提问也唤醒会话。
- `slash.rs` 合并助理菜单、壳内动作、`/mcp` 与 `/llama` 管理入口、运行时资源和终端入口。拦截失效命令。
- `snippets.rs` 提供持久化的常用提示词库浮层，支持一键插入到输入框以及新建或删除模板。
- `tree.rs` 将 get_entries 分支展开为平面行。
- `usage.rs` 汇总会话上下文、缓存、用量及限额。
- `usage_popup.rs` 按区块呈现用量并提供压缩入口。

[PROTOCOL]: Update this header on change, then check AGENTS.md
