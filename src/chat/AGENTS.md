# src/chat/
> L2 | Parent: ../AGENTS.md

- `composer.rs` 排布模型与编辑区。选择、拖放和粘贴共用附件队列。右键打开编辑菜单。
- `submission.rs` 核对模型的图片能力。图片写入 prompt.images。拒收保留完整草稿。
- `commands.rs` 优先分派本机面板。手动命令和指定路径导出复用窗口内确认框。
- `action_panel.rs` 绑定六项菜单操作与命令。按进程和会话隔离异步结果。
- `action_view.rs` 绘制面板、复核和回执。复核按钮独立于正文滚动区。
- `action_lists.rs` 筛选快捷键、标明场景。仅绘制可见行，支持模型多选和排序。
- `action_delivery.rs` 复核文件版本与 Pi 活动分支。回执过期时取消复核。
- `runtime.rs` 配对出队和实际提问。保留撤回的附件。拼接手动命令输出并核对退出码。
- `terminal.rs` 旧进程退出后才交接。模型重连保留原搜索框。
- `timeline.rs` 映射可见行。仅在跟随底部时定位新答复首行。记录最近的公开进度说明。
- `transcript.rs` 先确定正文列宽再测量结果和展开的过程。隐藏行不排版。
- `message_actions.rs` 逐条复制。按轮切换过程。进度条显示工具与一条公开说明。
- `edit.rs` 隔离草稿。分叉后再次核对图片、正文和活动会话，再重发。
- `dialog.rs` 隔离问答与草稿。新问题替换旧问题时取消旧请求。
- `history.rs` 回放历史和独立工具结果。按实际提问顺序排列排队消息，校正行号。
- `tool_trace.rs` 统一实时与回放的参数、结果和附加数据。保留手动命令与退出状态。
- `stream.rs` 按块校正流式文本。补全只有最终消息的回复与未发出执行事件的调用。
- `log_viewer.rs` 切换完整输出、调用参数和附加数据。按需读取 Pi 临时日志。
- `markdown_cache.rs` 按行号复用解析结果和自然宽度。限制行数与文本量。
- `model_picker.rs` 选模与轮换共用启动时加载的目录。读取 Pi 声明的图片输入能力。
- `model_sync.rs` 合并刷新请求与文件变更。保护在途任务、草稿与临时会话。
- `overlays.rs` 在主题弹层绘制斜杠菜单及会话树。
- `plugin_form.rs` 将多项表单问题逐项提交给插件。
- `plugin_prompt.rs` 接受插件向用户发出的单项提问。
- `plugin_view.rs` 在工具消息内渲染插件视图。
- `remote.rs` 校验插件会话命令，复用消息行并关联 RPC 回应。
- `slash.rs` 合并助理菜单、壳内动作、运行时资源和终端入口。拦截失效命令。
- `tree.rs` 将 get_entries 分支展开为平面行。
- `usage.rs` 汇总会话上下文、缓存、用量及限额。
- `usage_popup.rs` 按区块呈现用量并提供压缩入口。

[PROTOCOL]: Update this header on change, then check AGENTS.md
