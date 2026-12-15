# src/wallpaper/
> L2 | Parent: ../AGENTS.md

- `config.rs` 版本 3 保存默认值、统一开关、逐图压暗和玻璃参数。读取版本 1 与 2。
- `dimming.rs` 按路径保存开关和压暗值。壁纸与玻璃都读取已上屏图片的值。
- `library.rs` 扫描最多 8 个目录并去重。图库上限为 2000 张。来源离线且图库为空时保留选图。
- `decoder.rs` 校验文件并生成壁纸纹理和强调色。为模糊保留长边不超过 256 像素的小图。
- `frost.rs` 合并连续调节，后台生成当前强度的纹理。零模糊复用原图。

[PROTOCOL]: Update this header on change, then check AGENTS.md
