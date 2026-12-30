#!/usr/bin/env bash
# Non-root integration tests. Keep system package operations inside test doubles.
set -euo pipefail
cd "$(dirname "$0")/.."
testdir=$(mktemp -d)
trap 'rm -rf -- "$testdir"' EXIT
export HOME="$testdir/test home" XDG_DATA_HOME="$testdir/data"
export PATH="$testdir/bin:$PATH"
mkdir -p "$HOME" "$testdir/bin"
ln -s "$PWD/dist/0.6.1" "$testdir/0.6.1"
printf '#!/bin/bash\necho "$*" >> "$HOME/commands"\n' > "$testdir/bin/sudo"
printf '#!/bin/bash\nexit 1\n' > "$testdir/bin/pacman"
cp "$testdir/bin/pacman" "$testdir/bin/dpkg-query"
chmod +x "$testdir"/bin/*
for system in debian arch; do
  file="dist/install-$system.sh"
  bash -n "$file"
  for ver in 12 13; do
    if [[ $system == arch && $ver == 12 ]]; then continue; fi
    sed "s|^source /etc/os-release|ID=$system; VERSION_ID=$ver|" "$file" > "$testdir/test.sh"
    : > "$HOME/commands"
    bash "$testdir/test.sh" --check >/dev/null
    [[ ! -s $HOME/commands ]]
    bash "$testdir/test.sh" >/dev/null
    case "$system/$ver" in
      debian/12) grep -F 'libgtk-3-0 ' "$HOME/commands" ;;
      debian/13) grep -F 'libgtk-3-0t64 ' "$HOME/commands" ;;
      arch/*) grep -F 'pacman -S --needed --noconfirm gtk3 librsvg libxtst gtk-layer-shell xkeyboard-config noto-fonts-cjk ttf-opensans' "$HOME/commands" ;;
    esac
    cmp "$HOME/.local/bin/qinglan" target/x86_64-unknown-linux-gnu/release/qinglan
    test -s "$XDG_DATA_HOME/icons/hicolor/scalable/apps/qinglan-rust.svg"
    desktop-file-validate "$XDG_DATA_HOME/applications/qinglan-rust.desktop"
    bash "$testdir/test.sh" >/dev/null
    bash "$testdir/test.sh" --uninstall >/dev/null
    [[ ! -e $HOME/.local/bin/qinglan && ! -e $XDG_DATA_HOME/applications/qinglan-rust.desktop ]]
  done
done
for machine in arm64 armhf; do
  sed -e 's|^source /etc/os-release|ID=debian; VERSION_ID=13|' -e "s/machine=\$(dpkg --print-architecture)/machine=$machine/" dist/install-debian.sh > "$testdir/test.sh"
  bash "$testdir/test.sh" --check
done
sed 's/; hash=/; hash=00/' "$testdir/test.sh" > "$testdir/corrupt"
if bash "$testdir/corrupt" --check >/dev/null 2>&1; then exit 1; fi
echo '安装、重复安装、图标、菜单格式、卸载、架构选择与损坏检测通过。'
