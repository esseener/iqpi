# script/
> L2 | Parent: ../AGENTS.md

- `bench/` 执行应用性能基准。
- `brand-frame.rs` 金箔猫头鹰徽章 1:1 居中定位与深曜石底座合成，供头像与图标共用。
- `brand-icons.rs` 生成并校验应用图标、站点箔面和分享图。
- `bundle-linux.sh` 从 iqpi 构建 Linux 包。保留桌面入口与图标名。
- `bundle-pi-offline.ps1` 校验原始下载，按固定顺序写出离线安装包。
- `bundle-windows.ps1` 只归档程序、许可和空 data 目录。配置证书环境变量时打包前自动 Authenticode 签名。
- `install-windows.ps1` 免管理员轻量安装到用户目录，创建桌面与开始菜单图标及系统卸载项，保留 data 目录。
- `bundle.sh` 从 iqpi 构建 macOS 应用。保留包内程序名。
- `changelog-template.html` 提供更新日志页面布局。
- `changelog.py` 从提交信息提取发行变更。
- `icon_from_mark.py` 旧 SVG 转换工具，定稿图标生成流程不调用。
- `linux-deps.sh` 准备 Linux 构建依赖。
- `linux-vm.sh` 在虚拟机中测试 Linux 版本。
- `make-icon.sh` 调用 Rust 图标生成工具。
- `notarize.sh` 提交 macOS 公证。
- `release.sh` 一起推送主分支与版本标签。核验后单独发布便携包。
- `third-party-licenses.sh` 为 macOS 和 Linux 收集依赖与语法许可。
- `upload-release-asset.sh` 将打包产物附到发行版本。
- `verify.ps1` 串联 fmt、clippy、单测、图标校验、PS 语法检查与 GEB 文档同构门禁。

[PROTOCOL]: Update this header on change, then check AGENTS.md
