#!/usr/bin/env bash
# Qinglan 0.6.0 • installer for debian (x86_64, ARM64, ARMv7 hard-float)
set -euo pipefail
fail() { echo "青岚：$*" >&2; exit 1; }
target=debian
mode=${1:-install}
case "$mode" in
  install|--check|--uninstall) ;;
  *) fail "用法：bash $0 [--check | --uninstall]" ;;
esac
((EUID != 0)) || fail "请使用桌面用户运行，勿在整个脚本前加 sudo。"
[[ $HOME = /* && $HOME != / ]] || fail "HOME 无效。"
bin="$HOME/.local/bin/qinglan"
app="$HOME/.local/share/qinglan-rust"
menu="${XDG_DATA_HOME:-$HOME/.local/share}/applications/qinglan-rust.desktop"
icon="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps/qinglan-rust.svg"
marker="$app/installed.sha256"
if [[ -e $bin || -L $bin ]]; then
  [[ -f $marker && ! -L $bin && -f $bin ]] || fail "发现非本安装器管理的 $bin，已停止。"
  [[ $(sha256sum < "$bin" | cut -d' ' -f1) == "$(cat "$marker")" ]] || fail "已安装的文件被修改，请先备份。"
fi
if [[ -e $menu || -L $menu ]]; then
  [[ ! -L $menu ]] && grep -qx 'X-Qinglan-Managed=true' "$menu" || fail "已有其他同名菜单项。"
fi
if [[ $mode == --uninstall ]]; then
  [[ -f $marker ]] || fail "找不到安装记录。"
  rm -f -- "$bin" "$menu" "$icon" "$marker" "$app/jieba-LICENSE.txt" "$app/pypinyin-LICENSE.txt"
  rmdir -- "$app" 2>/dev/null || true
  echo "已卸载青岚，保留系统依赖。"
  exit 0
fi
source /etc/os-release
[[ $ID == "$target" || ( $target == arch && $ID == archarm ) ]] || fail "此脚本适用于 $target，当前系统是 $ID。"
machine=$(uname -m)
if [[ $target == debian ]]; then
  machine=$(dpkg --print-architecture)
elif [[ $machine == aarch64 && $(getconf LONG_BIT) == 32 ]]; then
  machine=armv7l
fi
case "$machine" in
  amd64|x86_64) arch=x86_64; hash=c37f3eed56db652d1d198928bb21d339a0786d7246ddb6244e9f7a9d3fa930e5 ;;
  aarch64|arm64) arch=arm64; hash=4dad52b94889d87771e573e6cbd27047c81e3fda6459e647ee1c249f13166d66 ;;
  armv7l|armv7h|armv8l|armhf) arch=armv7; hash=e3f4902f1d07772d42c9caf80ec5071155854d220ddb79b2fcd67e23922bab79 ;;
  *) fail "不支持 $machine。需要 x86_64、ARM64 或 ARMv7 硬浮点。" ;;
esac
echo "青岚 0.6.0 · $arch"
missing=()
case "$target" in
  debian)
    ver=${VERSION_ID%%.*}
    [[ $ver =~ ^[0-9]+$ && $ver -ge 12 ]] || fail "需要 Debian 12 或更高版本。"
    gtk=libgtk-3-0
    if ((ver >= 13)); then gtk=libgtk-3-0t64; fi
    for pkg in "$gtk" librsvg2-2 libxtst6 libgtk-layer-shell0 xkb-data fonts-noto-cjk fonts-open-sans; do
      [[ $(dpkg-query -W -f='${Status}' "$pkg" 2>/dev/null || true) == 'install ok installed' ]] || missing+=("$pkg")
    done ;;
  arch)
    for pkg in gtk3 librsvg libxtst gtk-layer-shell xkeyboard-config noto-fonts-cjk ttf-opensans; do
      pacman -Q "$pkg" >/dev/null 2>&1 || missing+=("$pkg")
    done ;;
esac
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
file="0.6.0/qinglan-$arch.tar.gz"
local_file="$(dirname "$(realpath "$0")")/$file"
if [[ -f $local_file ]]; then
  cp -- "$local_file" "$tmp/payload.tar.gz"
else
  command -v curl >/dev/null || fail "请先安装 curl 或下载包含 dist 的完整项目。"
  curl -fsSL --retry 3 "https://raw.githubusercontent.com/scaraOvO/qinglan-rust/main/dist/$file" -o "$tmp/payload.tar.gz"
fi
echo "$hash  $tmp/payload.tar.gz" | sha256sum -c -
tar -xzf "$tmp/payload.tar.gz" -C "$tmp" --no-same-owner qinglan jieba-LICENSE.txt pypinyin-LICENSE.txt qinglan.svg
if ((${#missing[@]})); then echo "缺少依赖：${missing[*]}"; fi
if [[ $mode == --check ]]; then echo '系统和内置包校验完成，未安装。'; exit 0; fi
if ((${#missing[@]})); then
  command -v sudo >/dev/null || fail "请让管理员安装上述依赖后重新运行。"
  if [[ $target == debian ]]; then
    sudo apt-get update
    sudo apt-get install -y --no-remove "${missing[@]}"
  else
    sudo pacman -S --needed --noconfirm "${missing[@]}"
  fi
fi
mkdir -p -- "$(dirname "$icon")" "$(dirname "$bin")" "$app" "$(dirname "$menu")"
stage=$(mktemp -d "$(dirname "$bin")/.qinglan.XXXXXXXX")
trap 'rm -rf -- "$tmp" "$stage"' EXIT
install -m755 "$tmp/qinglan" "$stage/qinglan"
"$stage/qinglan" --help >/dev/null
install -m644 "$tmp/"*-LICENSE.txt "$app/"
cat > "$tmp/menu" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=青岚屏幕键盘
Keywords=青岚;输入法;屏幕键盘;qinglan;keyboard;
Comment=屏幕键盘，支持 Niri 和 X11
Exec=sh -c "exec \\"\\$HOME/.local/bin/qinglan\\""
Icon=qinglan-rust
Categories=Utility;Accessibility;
Terminal=false
X-Qinglan-Managed=true
Actions=Show;Quit;

[Desktop Action Show]
Name=显示键盘
Exec=sh -c "exec \\"\\$HOME/.local/bin/qinglan\\" --show"

[Desktop Action Quit]
Name=退出青岚
Exec=sh -c "exec \\"\\$HOME/.local/bin/qinglan\\" --quit"
DESKTOP
mv -fT -- "$stage/qinglan" "$bin"
sha256sum < "$bin" | cut -d' ' -f1 > "$marker"
install -m644 "$tmp/qinglan.svg" "$icon"
install -m644 "$tmp/menu" "$menu"
echo "已安装至 $bin。启动后点击托盘中的青岚图标切换键盘。"
echo "无托盘时运行 $bin --toggle。若旧版正在运行，请先退出旧版。"
