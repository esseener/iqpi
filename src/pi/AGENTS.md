# pi/
> L2 | Parent: ../AGENTS.md

- `capabilities.rs` 定位匹配版本的包并比对协议。只采纳有限的显示选项。
- `sdk.rs` 校验包与会话文件版本。通过标准输入调用 Pi，按动作核对回执。
- `session_import.rs` 只读校验 JSONL。确认后按快照独占创建会话副本。
- `trust.rs` 读取最近的继承决定。持锁复核确认范围，再改写 trust.json。
- `terminal.rs` 构造带原会话路径的独立终端。包资源选择器仅传 config。
- `process.rs` 并行写入可选请求和排空输出。超时时结束子进程树。
- `registry.rs` 限制发布元数据与包搜索请求。校验 npm 包名。
- `settings_file.rs` 与 Pi 共用配置目录锁。读改写期间持锁，按原路径原子替换。
- `tests.rs` 验证版本范围、目录参数、环境变量和显式提示词的优先级。

[PROTOCOL]: Update this header on change, then check AGENTS.md
