#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p aether-gpui --features glass-pilot,visual-test --example glass_pilot -j 2
app="dist/Aether Glass Pilot.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/debug/examples/glass_pilot "$app/Contents/MacOS/glass-pilot"
strip -S "$app/Contents/MacOS/glass-pilot"
cp packaging/macos/GlassPilot-Info.plist "$app/Contents/Info.plist"
cp packaging/macos/icon.icns "$app/Contents/Resources/icon.icns"
cp LICENSE "$app/Contents/Resources/LICENSE"
codesign --force --sign - "$app"
codesign --verify --deep --strict "$app"
printf 'Built: %s/%s\n' "$PWD" "$app"
