# pi/
> L2 | Parent: ../AGENTS.md

- `capabilities.rs` 定位 npm 或托管目录。切换发行版本后重新核对协议。
- `context_files.rs` 扫描全局及项目祖先目录中的 AGENTS.md 与 CLAUDE.md 上下文文件。
- `llama.rs` 访问 llama.cpp router 与 Hugging Face GGUF API，列举、加载、卸载并拉取本地模型。
- `mcp.rs` 读写全局与项目 mcp.json。探测 pi mcp list --json 状态并执行 OAuth 登入手续。
- `models_file.rs` 读写与校验 models.json 自定义供应商及模型清单，保留 headers 和 compat 等附加字段。
- `installer.rs` Windows 首次安装共用锁定包。校验并试运行后才登记用户 PATH。
- `sdk.rs` 校验包与会话文件版本。通过标准输入调用 Pi，按动作核对分享、JSONL 导出、包资源开关与反馈回执。
- `session_import.rs` 只读校验 JSONL。确认后按快照独占创建会话副本。
- `trust.rs` 读取最近的继承决定。持锁复核确认范围，再改写 trust.json。
- `terminal.rs` 校验会话交接参数，按需构造独立原生会话终端。
- `process.rs` 按调用方上限排空输出。超时时结束子进程树。
- `profile.rs` 无会话时查询本机 Pi。只比较配置文件元数据，不读取凭据。
- `registry.rs` 限制发布元数据与包搜索请求。校验 npm 包名。
- `settings_file.rs` 与 Pi 共用配置目录锁。读改写期间持锁，按原路径原子替换。
- `shim.rs` 解析 Windows npm 与托管 `.cmd` 包装脚本为直连 `node.exe <cli.js>` 参数，绕过冗余壳进程并兜底回退。
- `tests.rs` 验证版本范围、目录参数、环境变量和显式提示词的优先级。

[PROTOCOL]: Update this header on change, then check AGENTS.md
