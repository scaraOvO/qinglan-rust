#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ $(uname -m) == x86_64 ]] || { echo "需要 x86_64 构建机"; exit 1; }
cargo build --locked --offline --release --target x86_64-unknown-linux-gnu
mkdir -p dist
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
install -m755 target/x86_64-unknown-linux-gnu/release/qinglan "$tmp/qinglan"
install -m644 assets/*-LICENSE.txt "$tmp/"
tar --format=gnu --mtime=@0 --owner=0 --group=0 -C "$tmp" -cf - qinglan jieba-LICENSE.txt pypinyin-LICENSE.txt | gzip -n > "$tmp/data.gz"
hash=$(sha256sum < "$tmp/data.gz" | cut -d' ' -f1)
for system in debian arch; do
  file=dist/install-$system.sh
  {
    sed -e "s/@OS@/$system/g" -e '/^@PAYLOAD@$/,$d' packaging/installer.in
    base64 "$tmp/data.gz"
    sed -e "s/@HASH@/$hash/g" -e '1,/^@PAYLOAD@$/d' packaging/installer.in
  } > "$file"
  bash -n "$file"
  chmod 755 "$file"
done
(cd dist && sha256sum install-*.sh > SHA256SUMS)
