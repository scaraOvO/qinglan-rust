# 青岚屏幕键盘 · Rust 0.3.0

启动后在屏幕底部显示键盘。点击目标应用的输入框后，直接用青岚输入拼音、英文、数字和符号。词库内置，打字无需联网。

![Niri 上使用青岚向 Mousepad 输入中文](docs/niri.png)

上图的白色窗口是 Mousepad 编辑器。青岚仅占底部键盘区域，Niri 会为键盘预留空间。

## 安装或从 0.2 升级

先关闭旧版。以下命令适用于 x86_64，使用普通用户运行。两个安装脚本都包含预编译程序，先校验压缩包，再安装到 `~/.local/bin/qinglan`。只有补齐系统依赖时才调用 sudo。Arch 使用现有 pacman 数据库，请先确保系统已正常更新。

**Arch Linux / Niri**

```bash
curl -fL --retry 3 https://raw.githubusercontent.com/scaraOvO/qinglan-rust/main/dist/install-arch.sh -o install-arch.sh && bash install-arch.sh
```

**Debian 12 / 13**

```bash
curl -fL --retry 3 https://raw.githubusercontent.com/scaraOvO/qinglan-rust/main/dist/install-debian.sh -o install-debian.sh && bash install-debian.sh
```

从应用菜单选择「青岚屏幕键盘」，或运行以下命令。

```bash
~/.local/bin/qinglan
```

附加 `--dark` 可启动深色键盘。保留 `--desktop` 兼容旧快捷方式。只有 `--demo` 会打开独立的山景试打页。若仍显示旧窗口，请退出已运行的 0.2 进程，并确认使用上面的程序路径。

可在执行安装脚本时添加 `--check` 只做检查，或添加 `--uninstall` 卸载当前用户的程序与菜单项，保留系统依赖。[安装器模板](packaging/installer.in) · [校验值](dist/SHA256SUMS)

## Niri 与 X11

- **Niri** 使用 layer-shell 和 virtual-keyboard-v1。键盘在独立图层上，名称为 qinglan，键盘焦点保留在目标应用。直接发送虚拟按键，不使用剪贴板、wtype 或特权输入服务。无需另写窗口规则。
- **收起与恢复** 在没有待选拼音时，点右上角叉号左侧的键盘图标。Niri 会把空间还给其他窗口，点底部箭头恢复。叉号退出程序。
- **X11** 使用可拖动的置顶窗口。中文和符号通过 Ctrl+V 提交，会覆盖剪贴板，终端等特殊应用可能不兼容。
- 其他 Wayland 桌面必须同时提供上述两个协议。缺少协议时显示错误并退出。请勿使用青岚输入密码或敏感信息。当前为手动打开和收起，不会随输入框自动弹出。

![输入中英文后的编辑器和功能键](docs/typing.png)

<details>
<summary>查看收起效果</summary>

![键盘收起，点底部箭头恢复](docs/collapsed.png)
</details>

## 操作

- 点击候选或用空格选择第一项。下箭头展开候选，左右翻页。回车直接提交拼音原文。
- 顶排字母长按约 440 毫秒输入数字。长按退格连续删除，左右滑动空格移动光标。
- 中 / EN 切换语言。上箭头切换一次大写。123 和笑脸键打开符号和表情面板。
- 工具栏提供 Esc、Tab、Del、四个方向键和日夜切换。离线拼音支持全拼和部分简拼，使用静态词频排序。

## 构建与验证

使用 Rust 1.85.1、Cargo、GNU 链接器和 gzip。系统需安装 GTK 3、gtk-layer-shell、Pango、Cairo、librsvg、X11、Xtst、XKB 数据和中文字体。发行版包名见安装器模板。

```bash
cargo fetch --locked
cargo test --offline --locked
cargo build --release --offline --locked
./target/release/qinglan
```

在 x86_64 Linux 上运行 `bash packaging/build-installers.sh` 生成 dist 文件，再运行 `bash packaging/test-installers.sh` 验证安装与卸载。测试依赖 desktop-file-utils，系统包安装使用模拟命令。

在 Debian 13 宿主内使用 Arch 的 Niri 26.04 软件包启动嵌套会话，用模拟点击验证 Mousepad 保持焦点，中文选词、英文、退格、左移、回车、收起和恢复生效。另用 Xvfb 测试 X11 输入。尚未在完整 Arch 环境或实体触屏上测试。

词表沿用青岚初版，由 jieba 0.42.1 词频和 pypinyin 0.56.0 读音生成，含手工校正。相关许可见 assets。
