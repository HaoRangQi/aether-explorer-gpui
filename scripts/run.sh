#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/build-app.sh --debug
exec "$PWD/dist/Aether Explorer GPUI.app/Contents/MacOS/aether-gpui" "$@"
