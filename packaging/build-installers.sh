#!/usr/bin/env bash
# Linkers and target sysroots must be configured for all three Linux targets.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
dir="dist/$version"
mkdir -p "$dir"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
targets=(x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf)
names=(x86_64 arm64 armv7)
cargo build --locked --offline --release --target "${targets[0]}" --target "${targets[1]}" --target "${targets[2]}"
install -m644 assets/*-LICENSE.txt assets/qinglan.svg "$tmp/"
args=(-e "s/@VERSION@/$version/g")
for i in 0 1 2; do
  arch=${names[i]}
  path="$dir/qinglan-$arch.tar.gz"
  install -m755 "target/${targets[i]}/release/qinglan" "$tmp/qinglan"
  tar --format=gnu --mtime=@0 --owner=0 --group=0 -C "$tmp" -cf - qinglan jieba-LICENSE.txt pypinyin-LICENSE.txt qinglan.svg | gzip -n > "$path"
  hash=$(sha256sum < "$path" | cut -d' ' -f1)
  args+=(-e "s/@$arch@/$hash/g")
done
for system in debian arch; do
  file=dist/install-$system.sh
  sed -e "s/@OS@/$system/g" "${args[@]}" packaging/installer.in > "$file"
  bash -n "$file"
  chmod 755 "$file"
done
(cd dist && sha256sum install-*.sh "$version"/qinglan-*.tar.gz > SHA256SUMS)
