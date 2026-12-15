# src/chat/
> L2 | Parent: ../AGENTS.md

- `composer.rs` 按列宽排布模型、附件和队列。编辑时显示取消和重新发送。
- `submission.rs` 分流命令与普通提交。重发收到确认后归还草稿，拒收保留编辑状态。
- `commands.rs` 优先分派本机面板。手动命令和指定路径导出复用窗口内确认框。
- `action_panel.rs` 绑定六项菜单操作与命令。按进程和会话隔离异步结果。
- `action_view.rs` 绘制面板、复核和回执。复核按钮独立于正文滚动区。
- `action_lists.rs` 筛选快捷键、标明场景。仅绘制可见行，支持模型多选和排序。
- `action_delivery.rs` 复核文件版本与 Pi 活动分支。回执过期时取消复核。
- `runtime.rs` 配对队列出队与实际提问。跟踪命令结果、扩展组件和思考显示偏好。
- `terminal.rs` 旧进程退出后才交接。模型重连保留原搜索框。
- `timeline.rs` 按轮映射原始行和可见行。仅替换变化的区间。折叠流式增量不触发重绘。
- `transcript.rs` 分角色绘制结果与展开后的过程。只在展开时排版过程正文。
- `message_actions.rs` 逐条复制。按轮切换过程。工作提示复用会话动画时钟。
- `edit.rs` 隔离草稿。按活动分支和还原后的正文定位原问题。分叉回放后重发。
- `dialog.rs` 隔离问答与草稿。新问题替换旧问题时取消旧请求。
- `history.rs` 回放历史。按实际提问顺序排列补充与排队消息，校正行号。
- `log_viewer.rs` 展开单次工具调用的完整日志。
- `markdown_cache.rs` 按行号复用解析结果和自然宽度。限制行数与文本量。
- `model_picker.rs` 绑定 RPC 请求。选模与轮换共用启动时加载的目录。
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
