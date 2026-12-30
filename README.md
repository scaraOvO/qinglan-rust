<img src="assets/qinglan.svg" width="88" alt="青岚图标">

# 青岚屏幕键盘 · 0.6.1

Rust 编写的 Linux 悬浮触屏键盘，支持离线拼音、英文和符号。启动后只显示托盘图标，点击图标切换键盘。键盘浮在应用上方，保留目标应用的输入焦点和窗口大小。

![Niri 屏幕底部铺满模式](docs/wide7.png)

## 0.6.1 新功能

- 首次展开默认贴底铺满。收起箭头左边的图标表示切换目标，窗口图标切换到悬浮，横向双箭头切换到铺满。重启后恢复上次模式，升级时保留已保存的选择。同一次运行中保留拖动位置。
- 在 Niri 下，若终端的 WAYLAND_DISPLAY 缺失或失效，会尝试从 NIRI_SOCKET 或当前用户运行目录内唯一可连接的 Wayland 显示器恢复连接。若仍无法启动，在桌面终端运行 `~/.local/bin/qinglan --diagnose` 检查环境和协议支持。
- 从「设置」进入「配色与调色板」。可选青岚、海蓝、紫藤、玫瑰、琥珀、松林，也可以拖动红、绿、蓝滑条自定义颜色。点击「完成」回到键盘。
- 自定义颜色和铺满模式自动保存在 `$XDG_CONFIG_HOME/qinglan/appearance`，默认路径为 `~/.config/qinglan/appearance`。
- 简化了托盘和应用图标，移除了右上角的退出按钮。向下箭头可收起键盘。

![调色板](docs/color7.png)

## 拼音和手势

参考 [青岚 Android](https://github.com/scaraOvO/qinglan-android) 的拼音引擎与操作方式，在 Linux 版用 Rust 实现。没有待选拼音时，点键盘上方的「设置」即可调整选项。

- 默认开启智能组句、简拼和相邻字母纠错。试试 `woxihuanqinglan` → 我喜欢青岚、`zms` → 怎么说、`nihoa` → 你好。
- 模糊音可选，支持 z/zh、c/ch、s/sh、n/l、an/ang、en/eng、in/ing。
- 选词记忆默认关闭。开启后只在内存里记录手动点选的候选词，每种拼音最多保留最近 5 个。关闭或退出即清空。Linux 键盘无法可靠识别密码框，敏感输入时请关闭记忆。拼音设置只在本次运行期间生效。
- 上滑或长按字母输入右上角的数字、符号。双击 Shift 锁定大写，再点一次解除。长按方向键、Del 或退格键可连发。

[拼音候选](docs/pin7.png) · [悬浮模式](docs/floating7.png)

[仅显示托盘](docs/hidden6.png) · [图标 SVG](assets/qinglan.svg)

## 安装或升级

先退出旧版，以普通用户运行。安装脚本会将程序装到 `~/.local/bin/qinglan`，并添加应用菜单项与图标。仅在需要补齐依赖时调用 sudo。安装不会替你修改 Niri、状态栏或登录启动配置。

**Arch Linux / Arch Linux ARM**（先确保系统已正常更新）

```bash
curl -fL --retry 3 https://raw.githubusercontent.com/scaraOvO/qinglan-rust/main/dist/install-arch.sh -o install-arch.sh && bash install-arch.sh
```

**Debian 12 / 13**

```bash
curl -fL --retry 3 https://raw.githubusercontent.com/scaraOvO/qinglan-rust/main/dist/install-debian.sh -o install-debian.sh && bash install-debian.sh
```

| Linux 用户环境 | 下载的预编译包 |
| --- | --- |
| AMD64 / x86_64 | [x86_64](dist/0.6.1/qinglan-x86_64.tar.gz) |
| AArch64 / ARM64 | [ARM64](dist/0.6.1/qinglan-arm64.tar.gz) |
| ARMv7 / armhf 硬浮点 | [ARMv7](dist/0.6.1/qinglan-armv7.tar.gz) |

运行环境需要 glibc 2.34 或更新版本、GTK 3、gtk-layer-shell 和发行版可用的系统依赖。ARMv7 包针对硬浮点 ABI，不能用于 ARMv6 或软浮点系统。Debian 使用 dpkg 判断用户空间架构，Arch 使用内核架构和用户空间位数。

只下载脚本时，它会按架构获取对应包，并校验 SHA-256。完整仓库内运行 `bash dist/install-arch.sh` 或 `bash dist/install-debian.sh` 会优先使用相邻目录中的包。脚本支持 `--check` 检查和 `--uninstall` 卸载，卸载前请先退出程序。[校验值](dist/SHA256SUMS)

## 使用

1. 从应用菜单启动「青岚屏幕键盘」，或运行 `~/.local/bin/qinglan`。首次启动只在系统托盘显示青绿色键盘图标。再次启动同一程序会切换已运行实例。
2. 点击目标输入框，点击托盘图标显示键盘。再次点击图标，或点击键盘工具栏上的收起按钮隐藏键盘。要退出程序请运行 `~/.local/bin/qinglan --quit`。
3. 按住青绿色四向箭头拖动。位置限制在当前屏幕的可用区域内，收起再展开保留位置。拼音选词期间，拖动按钮在候选栏右侧。
4. 按 **123** 输入数字与常用符号，按 **#+=** 输入半角括号、单双引号、反斜杠等，按 **更多** 输入中文标点和数学符号。前两页覆盖全部 32 个可打印 ASCII 标点。按 **ABC** 返回字母。
5. 点候选词或按空格上屏，回车提交拼音字母。左右滑动空格移动光标。

## 状态栏与快捷键

需要会话 D-Bus 和支持 StatusNotifierItem 的托盘。在 Waybar 的 `modules-right` 列表中保留或加入 `"tray"`，其他状态栏开启系统托盘模块即可。若看不到图标，可在终端运行以下命令。

```bash
~/.local/bin/qinglan --toggle   # 显示或隐藏，未启动时立即显示
~/.local/bin/qinglan --show     # 显示
~/.local/bin/qinglan --hide     # 隐藏
~/.local/bin/qinglan --quit     # 退出
```

在 Niri 配置现有的 `binds` 块中，可选添加一条快捷键绑定。

```kdl
Mod+Shift+K { spawn "sh" "-c" "exec \"$HOME/.local/bin/qinglan\" --toggle"; }
```

首次启动可传 `--dark`，独立试打窗口使用 `--demo`。旧的 `--desktop` 参数等同于显式显示。

## 桌面支持与验证范围

- Niri 使用 layer-shell 和 virtual-keyboard-v1，图层命名为 qinglan。悬浮层不占平铺空间，不获取键盘焦点，键盘以外的区域可点击。Wayland 不使用剪贴板。
- X11 使用置顶窗口和 XTest，按标准美式键盘布局发送 ASCII，中文和其他非 ASCII 字符通过 Ctrl+V 提交，会覆盖系统剪贴板。请勿使用青岚输入敏感信息。
- 在 Debian 13 宿主上使用 Arch 的 Niri 26.04 和 Waybar 0.12 验证了托盘切换、拖动、中文与整串半角符号输入。X11 使用 Xvfb 验证。ARM64 与 ARMv7 二进制通过 QEMU 用户态模拟运行，并在 Niri 中验证中文输入。尚未在实体触摸屏、实体 ARM 板或完整 Arch 系统上验证。

## 源码构建

使用 Rust 1.85.1、Cargo、GNU 链接器和 gzip，系统库清单见 [安装器模板](packaging/installer.in)。在对应架构的 Linux 主机上执行以下命令。

```bash
cargo fetch --locked
cargo test --locked --offline
cargo build --release --locked --offline
./target/release/qinglan --show
```

重新打包所有架构前，需为 x86_64-unknown-linux-gnu、aarch64-unknown-linux-gnu、armv7-unknown-linux-gnueabihf 配置标准库、链接器和目标系统库。执行 `bash packaging/build-installers.sh` 生成三个压缩包、脚本和校验清单。在 x86_64 上运行 `bash packaging/test-installers.sh` 检查安装与卸载，需 desktop-file-utils，系统包安装使用模拟命令。

词表沿用青岚初版，由 jieba 0.42.1 词频和 pypinyin 0.56.0 读音生成，含手工校正。相关许可见 assets。
