# src/plugins/
> L2 | Parent: ../AGENTS.md

- `builtin.rs` 把 ask 与 secrets 插件编进程序，启动时写入数据目录。内容戳不变且文件齐全时不重复写盘。
- `form.rs` 解析插件提问表单的问题、选项与答案，核对答案是否完整。
- `settings.rs` 解析插件声明的设置项，校验取值并写回应用设置。

[PROTOCOL]: Update this header on change, then check AGENTS.md
