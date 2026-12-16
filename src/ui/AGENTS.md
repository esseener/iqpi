# src/ui/
> L2 | Parent: ../AGENTS.md

- `animation.rs` 仅在可见加载状态下启动 80 毫秒计时器。
- `button.rs` 统一文字和图标按钮。发送和重发使用金箔胶囊。
- `code_block.rs` 渲染代码块工具栏（语言、行数、换行/滚动、折叠、另存为、复制反馈、内联 SVG 与浏览器预览）与表格 Markdown/TSV 复制。
- `foil.rs` 共享箔面填充和空心圆角描边。为小字和图标采样。
- `glass.rs` 共用全窗壁纸投影。按透明度和压暗值混合磨砂纹理与中性底色。
- `icon.rs` 缓存透明金箔猫头鹰头像。用 SVG 蒙版绘制品牌和会话状态图标。
- `label.rs` 按实际宽度省略单行标题。绘制说明和加载提示。品牌字按字簇读取箔面。
- `lightbox.rs` 全窗毛玻璃大图灯箱，支持缩放、翻页、复制图片、另存为与定位文件。
- `list_item.rs` 为列表提供行布局。状态和悬停按钮共用一个网格单元。用金箔圆点标记活动会话。
- `math.rs` 把常见 LaTeX 命令转成 Unicode 数学排版。限制输入长度与嵌套深度。
- `media.rs` 后台拉取并缓存本地/远程/内联图片，提供 InlineMediaCard 与富媒体保存复制动作。
- `pi_gui_theme.rs` 将内置配色转换为语义颜色。
- `prompt.rs` 接管窗口确认。隔离快捷键，默认取消。鼠标和键盘都回传原始选项下标。
- `raster.rs` 统一限制文件和剪贴板位图的解码像素。校正方向并生成缩略图与纹理。
- `theme.rs` 按主题设置金箔曝光。弹层和对话共用壁纸投影与中性玻璃。
- `toast.rs` 在窗口底部居中显示 2 秒自动消隐的操作反馈轻提示。
- `user_theme.rs` 解析用户 JSON 主题并补齐缺失颜色。

[PROTOCOL]: Update this header on change, then check AGENTS.md
