# 青岚 0.2 · Rust 版

面向 Linux 横屏触控设备的离线拼音键盘。独立试打窗口展示山景，悬浮模式只显示键盘。Rust 代码通过系统动态库使用 GTK 3、Pango、Cairo、librsvg 和 X11。词典、图标和背景都在可执行文件内，运行无需 Python、Qt 或网络。

## 一键安装

支持 Debian 12、Debian 13 和 Arch Linux 的 x86_64 桌面。请用普通用户运行。脚本自带程序和词库，校验内置压缩包后安装到 `~/.local/bin/qinglan`，并创建应用菜单项。仅安装缺少的系统依赖时调用 sudo。Arch 使用现有 pacman 数据库，请先确保系统已正常更新。

**Debian**

```bash
curl -fL https://raw.githubusercontent.com/scaraOvO/qinglan-rust/main/dist/install-debian.sh -o install-debian.sh && bash install-debian.sh
```

**Arch Linux**

```bash
curl -fL https://raw.githubusercontent.com/scaraOvO/qinglan-rust/main/dist/install-arch.sh -o install-arch.sh && bash install-arch.sh
```

也可以先下载 [Debian 脚本](dist/install-debian.sh) 或 [Arch 脚本](dist/install-arch.sh)，对照 [SHA256SUMS](dist/SHA256SUMS) 校验后运行。脚本逻辑见 [安装器模板](packaging/installer.in)。下载后可在命令末尾添加 `--check` 只做检查，或添加 `--uninstall` 删除程序和菜单项，保留系统依赖。

在应用菜单中搜索「青岚输入法」。X11 下默认打开悬浮键盘，Wayland 下打开独立试打窗口。**悬浮模式提交中文及标点会覆盖剪贴板，请勿输入密码或其他敏感信息。**

![青岚日间模式](docs/day.png)

<details>
<summary>夜间模式</summary>

![青岚夜间模式](docs/night.png)

</details>

## 手动运行

预编译包适用于 x86_64 Linux，要求 glibc 2.34 或更新版本。Debian 13 或 Ubuntu 24.04 如缺系统库，可安装以下依赖。

```sh
sudo apt install libgtk-3-0t64 librsvg2-2 libxtst6 fonts-noto-cjk fonts-open-sans
```

Debian 12 或 Ubuntu 22.04 的 GTK 3 包名为 libgtk-3-0。安装后进入 ~/.local/bin 目录，或在自行编译后进入 target/release 目录运行。

```sh
./qinglan
```

在 X11 会话中，使用以下命令打开悬浮键盘，再点选其他应用的输入框。桌面模式使用 Ctrl+V 提交中文和符号，会覆盖系统剪贴板，输入内容可能保存在剪贴板历史中。请勿用于密码或其他敏感信息。

```sh
./qinglan --desktop
```

两个模式均可加 --dark 直接打开夜间主题。Wayland 下仅支持独立试打，暂无 IBus 或 Fcitx 集成。终端等不支持 Ctrl+V 的应用可能无法接收中文。默认假设标准键盘布局。

## 操作

- 输入全拼后触摸候选词，或按空格选择首选。向下箭头展开更多候选，左右箭头翻页。回车提交拼音原文。试打窗口没有待选拼音时回车清空当前行。
- 顶排字母长按约 440 毫秒输入数字。长按退格连续删除。左右滑动空格移动光标，若有待选拼音会先上屏。
- 中 / EN 切换语言。上箭头切换一次大写。123 和笑脸键打开符号、表情面板。
- 试打窗口右上角圆圈叉号清空文字，日月图标切换主题。悬浮模式通过顶部短条移动，右侧叉号关闭，无待选拼音时左上角可切换主题。
- 静态词典按词频排序，长句建议分词输入，不含联网预测和自学习。

## 从源码构建

下载源码包后进入 qinglan-rust 目录，准备 Rust 1.77+、Cargo、系统 C 链接器、gzip 和上文列出的系统库。不依赖第三方 Cargo 包。

```sh
cargo test --offline
cargo build --release --offline
./target/release/qinglan
```

src/input.rs 实现分词、候选和输入状态。src/ui.rs 和 src/paint.rs 处理布局与绘图。src/main.rs 处理 GTK 事件和手势。src/desktop.rs 负责跨应用提交。src/sys.rs 声明系统库接口。build.rs 构建时解压词典。

沿用青岚初版山景、图标和离线词表。词表由 jieba 0.42.1 词频和 pypinyin 0.56.0 读音生成，含手工校正，相关许可随包提供。

在 Debian 13 x86_64 上用 Rust 1.85.1 构建，通过单元测试和 Xvfb 模拟操作。已验证跨程序输入、滑动、长按和连续删除，未测试实体触摸屏。


## 重新生成安装器

使用 x86_64 Linux 和 GNU 工具链。在项目根目录运行以下命令，生成两个自包含的 Bash 脚本与 SHA-256 校验文件。测试需安装 desktop-file-utils，测试中的系统包安装命令均由模拟程序接收。

```bash
bash packaging/build-installers.sh
bash packaging/test-installers.sh
```

Debian 13 上已实测用户目录安装、启动检查和卸载。Debian 12 与 Arch 的依赖安装分支通过模拟测试，Arch 依赖名称已核对官方软件仓库索引。
