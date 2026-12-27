#!/usr/bin/env bash
# Non-root integration tests. Keep system package operations inside test doubles.
set -euo pipefail
cd "$(dirname "$0")/.."
testdir=$(mktemp -d)
trap 'rm -rf -- "$testdir"' EXIT
export HOME="$testdir/test home" XDG_DATA_HOME="$testdir/data"
export PATH="$testdir/bin:$PATH"
mkdir -p "$HOME" "$testdir/bin"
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
    desktop-file-validate "$XDG_DATA_HOME/applications/qinglan-rust.desktop"
    bash "$testdir/test.sh" >/dev/null
    bash "$testdir/test.sh" --uninstall >/dev/null
    [[ ! -e $HOME/.local/bin/qinglan && ! -e $XDG_DATA_HOME/applications/qinglan-rust.desktop ]]
  done
done
sed -e 's|^source /etc/os-release|ID=arch|' -e '/^echo ".*payload.tar.gz/s/^echo "./echo "XX/' "$file" > "$testdir/corrupt"
if bash "$testdir/corrupt" >/dev/null 2>&1; then exit 1; fi
echo '安装、重复安装、菜单格式、卸载与损坏检测通过。'
