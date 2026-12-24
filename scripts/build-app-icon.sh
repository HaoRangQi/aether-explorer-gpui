#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# 从同一矢量源更新 App、标题栏和网站，避免手工复制时漏掉一个入口。
temporary="$(mktemp -d "${TMPDIR:-/tmp}/aether-app-icon.XXXXXX")"
trap 'rm -r "$temporary"' EXIT
swift packaging/macos/generate-icon.swift "$temporary/Aether.iconset"
iconutil -c icns "$temporary/Aether.iconset" -o "$temporary/icon.icns"
cp "$temporary/icon.icns" packaging/macos/icon.icns
cp "$temporary/Aether.iconset/icon_512x512@2x.png" packaging/macos/icon.png
cp packaging/macos/icon.png site/assets/icon.png
printf 'Updated App ICNS, master PNG and website icon.\n'
