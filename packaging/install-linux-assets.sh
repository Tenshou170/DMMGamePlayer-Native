#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <filesystem-root>" >&2
  exit 2
fi

root="$1"
desktop_id=io.github.tenshou170.dmmgp-native

install -d "$root/usr/share/applications"
sed \
  -e 's/{{name}}/DMM Game Player (Native)/' \
  -e '/^{{#if comment}}Comment=/c\Comment=Independent Linux-native reimplementation of DMM Game Player' \
  -e '/^{{\/if}}Categories=/c\Categories=Game;' \
  -e 's/{{exec}}/dmmgp-native/g' \
  -e 's/{{icon}}/dmmgp-native/g' \
  packaging/dmmgp-native.desktop.template \
  > "$root/usr/share/applications/$desktop_id.desktop"
chmod 644 "$root/usr/share/applications/$desktop_id.desktop"
install -Dm644 packaging/io.github.tenshou170.dmmgp-native.metainfo.xml \
  "$root/usr/share/metainfo/$desktop_id.metainfo.xml"
install -Dm644 LICENSE "$root/usr/share/licenses/dmmgp-native/LICENSE"
install -Dm644 THIRD-PARTY-NOTICES.md \
  "$root/usr/share/licenses/dmmgp-native/THIRD-PARTY-NOTICES.md"

for size in 32 64 128; do
  install -Dm644 "src-tauri/icons/${size}x${size}.png" \
    "$root/usr/share/icons/hicolor/${size}x${size}/apps/dmmgp-native.png"
done
install -Dm644 src-tauri/icons/128x128@2x.png \
  "$root/usr/share/icons/hicolor/256x256/apps/dmmgp-native.png"
