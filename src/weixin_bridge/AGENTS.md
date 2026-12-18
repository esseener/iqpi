# src/weixin_bridge/
> L2 | Parent: ../AGENTS.md

- `parser.rs` 以符号链接安全检查 `sessions/*/current.json` 指向的活动 JSONL 会话；读取 Pi v1–v3 事件（保留 `provider/model` 前缀）、沿活动分支回溯并防环，超过 64 MiB 时截断并标记 `truncated`。仅处理本机会话文件，不启动 Pi RPC 或桥接守护进程。
- `local_api.rs` 读取并校验 `daemon/local-api.json`（拒绝符号链接、非回环主机、零端口/空令牌/失效 PID）；预检直连负载（最多 8 图、JSON <= 16 MiB）并通过纯标准库 `TcpStream` 提供 `fetch_status`（含 `started_at`/`tool_count`/`thinking_text`/`streaming_text`/`milestones`/`thinking_level`/`thinking_levels`）、`fetch_models`（支持 `refresh=1` 强制重读配置）、`set_model`、`set_thinking_level`、`reset_new_session`、`send_chat`、`abort_chat`，解析 Content-Length、chunked 与 EOF 响应，非 2xx 时透出 JSON `error`，端点 Debug 始终以 `[REDACTED]` 隐藏令牌。
- `local_api_tests.rs` 仅用临时目录与进程内 `127.0.0.1:0` 模拟 TCP 服务器测试 Bearer 头、JSON 负载与超限拦截、斜杠回执、模型（含 `refresh=1`）/思考/新对话端点、chunked/错误响应、端点校验与令牌脱敏，不触碰真实守护进程。

[PROTOCOL]: Update this header on change, then check AGENTS.md
