#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
output_directory="${AETHER_OUTPUT_DIR:-dist}"
app="$output_directory/Aether Explorer GPUI.app"
scripts/build-app.sh
stage=$(mktemp -d "${TMPDIR:-/tmp}/aether-gpui-dmg.XXXXXX")
trap 'rm -rf "$stage"' EXIT
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
hdiutil create -volname "Aether Explorer GPUI" -srcfolder "$stage" -ov -format UDZO "$output_directory/Aether Explorer GPUI.dmg"
