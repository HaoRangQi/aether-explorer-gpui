#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

build="${AETHER_BUILD_NUMBER:-1}"
output="${AETHER_OUTPUT_DIR:-}"
universal="${AETHER_UNIVERSAL:-0}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --build)
      [[ $# -ge 2 ]] || { printf 'Missing value after --build\n' >&2; exit 2; }
      build="$2"
      shift 2
      ;;
    --output)
      [[ $# -ge 2 ]] || { printf 'Missing value after --output\n' >&2; exit 2; }
      output="$2"
      shift 2
      ;;
    --universal)
      universal=1
      shift
      ;;
    *)
      printf 'Usage: %s [--build N] [--output DIR] [--universal]\n' "$0" >&2
      exit 2
      ;;
  esac
done

[[ "$build" =~ ^[1-9][0-9]*$ ]] || { printf 'build must be a positive integer\n' >&2; exit 2; }
version="$(python3 - <<'PY'
import pathlib, tomllib
print(tomllib.loads(pathlib.Path('Cargo.toml').read_text(encoding='utf-8'))['workspace']['package']['version'])
PY
)"
if [[ -z "$output" ]]; then
  output="dist/community-${version}"
fi

config() {
  python3 scripts/release-community.py config --field "$1"
}

export AETHER_BUILD_NUMBER="$build"
export AETHER_OUTPUT_DIR="$output"
export AETHER_GPUI_FEED_URL="$(config feedUrl)"
export AETHER_GPUI_SPARKLE_PUBLIC_KEY="$(config publicKey)"
export AETHER_UNIVERSAL="$universal"
# Community builds are intentionally ad-hoc; a Developer ID belongs to the
# separate release-macos.py path and a different signing contract.
unset AETHER_SIGNING_IDENTITY

scripts/build-app.sh
python3 scripts/release-community.py check --app "$output/Aether Explorer GPUI.app"
printf 'Built community app: %s\n' "$output/Aether Explorer GPUI.app"
