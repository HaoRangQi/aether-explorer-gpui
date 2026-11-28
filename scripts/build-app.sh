#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
profile="release"
artifact_directory="release"
if [[ $# -eq 1 && "$1" == "--debug" ]]; then
  profile="dev"
  artifact_directory="debug"
elif [[ $# -gt 0 ]]; then
  printf 'Usage: %s [--debug]\n' "$0" >&2
  exit 2
fi
output_app="dist/Aether Explorer GPUI.app"
app="dist/.Aether Explorer GPUI.building.app"
cleanup() {
  local build_exit_status=$?
  rm -rf "$app" || build_exit_status=1
  cargo clean --locked || build_exit_status=1
  exit "$build_exit_status"
}
trap cleanup EXIT
cargo clean --locked
cargo build --profile "$profile" --locked -p aether-gpui
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$app/Contents/Frameworks"
cp "target/$artifact_directory/aether-gpui" "$app/Contents/MacOS/aether-gpui"
cp packaging/macos/Info.plist "$app/Contents/Info.plist"
cp packaging/macos/icon.icns "$app/Contents/Resources/icon.icns"
cp LICENSE THIRD_PARTY_NOTICES.md "$app/Contents/Resources/"
ditto vendor/Sparkle/Sparkle.framework "$app/Contents/Frameworks/Sparkle.framework"
python3 - "$app/Contents/Info.plist" <<'PY'
import base64, json, os, pathlib, plistlib, subprocess, sys, urllib.parse
metadata = json.loads(subprocess.check_output(['cargo', 'metadata', '--format-version', '1', '--no-deps', '--locked']))
version = next(package['version'] for package in metadata['packages'] if package['name'] == 'aether-gpui')
p = pathlib.Path(sys.argv[1])
info = plistlib.loads(p.read_bytes())
info['CFBundleShortVersionString'] = version
build_number = os.environ.get('AETHER_BUILD_NUMBER', '1')
if not build_number.isdecimal() or int(build_number) < 1:
    raise SystemExit('AETHER_BUILD_NUMBER must be a positive integer')
info['CFBundleVersion'] = build_number
feed = os.environ.get('AETHER_GPUI_FEED_URL', '')
public_key = os.environ.get('AETHER_GPUI_SPARKLE_PUBLIC_KEY', '')
if bool(feed) != bool(public_key):
    raise SystemExit('Configure both AETHER_GPUI_FEED_URL and AETHER_GPUI_SPARKLE_PUBLIC_KEY')
if feed:
    url = urllib.parse.urlparse(feed)
    if url.scheme != 'https' or not url.hostname or url.username or url.password:
        raise SystemExit('Sparkle feed must be HTTPS without credentials')
    if len(base64.b64decode(public_key, validate=True)) != 32:
        raise SystemExit('Sparkle public key must encode 32 bytes')
    info.update(SUFeedURL=feed, SUPublicEDKey=public_key, SUEnableAutomaticChecks=False)
p.write_bytes(plistlib.dumps(info, sort_keys=False))
PY
if [[ -n "${AETHER_SIGNING_IDENTITY:-}" ]]; then
  framework="$app/Contents/Frameworks/Sparkle.framework/Versions/B"
  for nested in "$framework/Autoupdate" "$framework/XPCServices/Downloader.xpc" "$framework/XPCServices/Installer.xpc" "$framework/Updater.app"; do
    if [[ -e "$nested" ]]; then
      codesign --force --options runtime --timestamp --sign "$AETHER_SIGNING_IDENTITY" "$nested"
    fi
  done
  codesign --force --options runtime --timestamp --sign "$AETHER_SIGNING_IDENTITY" "$app/Contents/Frameworks/Sparkle.framework"
  codesign --force --options runtime --timestamp --entitlements packaging/macos/Entitlements.plist --sign "$AETHER_SIGNING_IDENTITY" "$app"
else
  codesign --force --entitlements packaging/macos/Entitlements.plist --sign - "$app"
fi
codesign --verify --deep --strict "$app"
rm -rf "$output_app"
mv "$app" "$output_app"
rm -f "dist/Aether Explorer GPUI.dmg"
printf 'Built: %s/%s\n' "$PWD" "$output_app"
