# src/ui/
> L2 | Parent: ../AGENTS.md

- `activity_bar.rs` 原生自绘黑曜石鎏金高定运行态状态条（30×30 GPU 矢量鎏金星环、极光玻璃幕、上下双轨液态金扫光与英文工具名中文短词映射），双端共用、空闲零耗时。
- `animation.rs` 在运行态黑金条可见时以 `window.request_animation_frame()` 锁定 60 FPS VSync，普通加载走 80ms 节流，空闲时零帧零 CPU。
- `button.rs` 统一文字和图标按钮。发送和重发使用金箔胶囊。
- `code_block.rs` 基于受限全局状态保留代码块开关（换行/折叠/另存为/复制反馈）、内联 SVG、浏览器预览与表格导出。
- `foil.rs` 共享箔面填充、`highlights_for` 高亮采样和空心圆角描边。为小字和图标采样。
- `glass.rs` 共用全窗壁纸投影。按透明度和压暗值混合磨砂纹理与中性底色。
- `icon.rs` 缓存透明金箔猫头鹰头像。用 SVG 蒙版绘制品牌和会话状态图标。
- `label.rs` 提供安全省略 `ClampedText` 与 `clamped_text` 规避多字节混排截断崩溃。绘制说明和加载提示。品牌字按字簇读取箔面。
- `lightbox.rs` 具备独立 Lightbox 焦点上下文的全窗毛玻璃大图灯箱，支持快捷键导航缩放、刷新重拉、复制图片、另存为与定位文件并在关闭时归还焦点。
- `list_item.rs` 为列表提供行布局。状态和悬停按钮共用一个网格单元。用金箔圆点标记活动会话。
- `math.rs` 把常见 LaTeX 命令转成 Unicode 数学排版。限制输入长度与嵌套深度。
- `media.rs` 使用唯一临时文件后台拉取并按条目与字节预算缓存图片，支持托盘后台收缩释放 GPU 纹理，提供序列号增量更新追踪与相对/正斜杠路径匹配，并绘制 InlineMediaCard。
- `pi_gui_theme.rs` 将内置配色转换为语义颜色。
- `prompt.rs` 接管窗口确认。隔离快捷键，默认取消。鼠标和键盘都回传原始选项下标。
- `raster.rs` 统一限制文件和剪贴板位图的解码像素。校正方向并生成缩略图与纹理。
- `theme.rs` 按主题设置金箔曝光。弹层和对话共用壁纸投影与中性玻璃。
- `toast.rs` 在窗口底部居中显示 2 秒自动消隐的操作反馈轻提示。
- `user_theme.rs` 解析用户 JSON 主题并补齐缺失颜色。

[PROTOCOL]: Update this header on change, then check AGENTS.md
