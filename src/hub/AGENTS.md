# src/hub/
> L2 | Parent: ../AGENTS.md

- `start.rs` 首页显示当前项目和模型概览。安装异常时提供修复入口。
- `closing.rs` 关闭、移除项目、退出和重启更新前识别草稿和任务并并发停机活跃 Pi 子进程；Windows 托盘确认弹窗内直选退出绕过活动提示拦截。
- `title_bar.rs` 单击标志切换左栏。右键和更多菜单按会话打开助理菜单。显示当前会话活跃渠道徽章、更新入口和窗口命中区。
- `panels.rs` 拖动条从中点渐隐。左栏可从边缘拉出。会话标签显示绑定扩展徽章。底部显示多选、撤销和 Pi 版本。
- `sidebar.rs` 保存会话分区、排序和未读。新分支沿用原组。按到期时间与 Pi 事件唤醒会话。
- `session_list.rs` 绘制分区、多选、重排目标、分页与会话绑定扩展徽章。按组复用独立草稿。将拖入的附件交给目标会话。
- `session_selection.rs` 按项目和可见顺序多选。批量整理前复核每个会话。整组修改一次撤回。
- `session_menu.rs` 单条和多选共用整理菜单。仅单条提供归档、关闭与删除，点外及 Esc 回退恢复会话焦点。
- `quick_switch.rs` 按项目、分组或标题切换会话。按需检索未载入的旧会话。
- `settings_frame.rs` 标记当前分类。按窗口高度布置壁纸控件。承接玻璃重置和滑轨拖动。
- `settings_page.rs` 切换八个分类，渲染助理口吻与自定义系统提示词、外观、Windows 托盘/通知/自启、微信随软保活开关、全局唤醒快捷键录制和语言。
- `pi_settings_page.rs` 默认显示终端配置。向同目录会话同步思考显示、四类提醒和即时指令。
- `pi_engine.rs` 常驻 Pi 内核、iqpi 外壳更新、更新镜像与口吻入口。展开后再构造七类高级选项。
- `pi_extra.rs` 显示模型轮换、终端选项和本机清单新增的有限显示选项。
- `pi_packages.rs` 按用户请求搜索安装官方包，在壳内展开扩展/技能/提示/主题资源开关矩阵与缓存上下文文件总览。
- `mcp_page.rs` 提供零终端 MCP 服务列表、实时探测、启停、暴露模式切换与 OAuth 登录管理。
- `models_editor.rs` 提供 models.json 自定义供应商与模型清单的可视化增删改表单。
- `pi_monitor.rs` 按单调时钟安排版本查询。首次安装期间暂停重复探测。
- `pi_install.rs` Windows 缺少 Pi 时显示来源、离线导入和安装阶段。
- `pi_profile.rs` 首页查询所选配置。窗口隐藏或最小化时暂停轮询，恢复时即时校对。
- `pi_status.rs` 显示安装版本、会话版本与差异。提供提醒开关和终端入口。
- `updates.rs` 标注 Pi 版本和 iqpi 外壳名。提供 Pi 内核、模型目录、iqpi 外壳更新与 HTTPS 镜像配置入口。
- `reload.rs` 汇集手动、自动与单会话重载。复核配置和忙闲。
- `llama_page.rs` 在设置页及 /llama 命令入口提供 llama.cpp 本地模型加载、卸载与 Hugging Face 拉取面板。
- `login.rs` 搜索及展开提供商，转发登录问答。确认退出前核对账户。
- `setups_page.rs` 编辑启动配置与常用 CLI 标志。项目菜单提供切换、重载和移除入口。
- `wallpaper_page.rs` 并列展示默认压暗、全部统一开关与玻璃选项。按需展开来源、缩放与轮换。
- `wallpaper_controls.rs` 全局设置和单图压暗共用滑轨与步进。单图拖动绑定原路径。
- `wallpaper_gallery.rs` 在选中图上调节压暗值。其他缩略图显示已启用的独立值。
- `search.rs` 复用快速切换的关键词。归档后废弃旧结果。打开匹配消息。

[PROTOCOL]: Update this header on change, then check AGENTS.md
