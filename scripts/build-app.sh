#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
profile="release"
artifact_directory="release"
if [[ $# -eq 1 && ( "$1" == "--debug" || "$1" == "--preview" ) ]]; then
  profile="dev"
  artifact_directory="debug"
elif [[ $# -gt 0 ]]; then
  printf 'Usage: %s [--debug|--preview]\n' "$0" >&2
  exit 2
fi
universal_targets=()
if [[ "${AETHER_UNIVERSAL:-0}" == "1" ]]; then
  universal_targets=(aarch64-apple-darwin x86_64-apple-darwin)
fi
output_directory="${AETHER_OUTPUT_DIR:-dist}"
output_app="$output_directory/Aether Explorer GPUI.app"
app="$output_directory/.Aether Explorer GPUI.building.app"
mkdir -p "$output_directory"
preview_cache=""
cleanup() {
  local build_exit_status=$?
  rm -rf "$app" || build_exit_status=1
  if [[ -n "$preview_cache" ]]; then
    rm -rf "$preview_cache" || build_exit_status=1
  fi
  exit "$build_exit_status"
}
trap cleanup EXIT
if [[ "${1:-}" == "--preview" ]]; then
  # 一次性本机试用：只清理由本次 mktemp 创建的缓存，不接管已有 target。
  preview_cache="$(mktemp -d "${TMPDIR:-/tmp}/aether-preview.XXXXXXXX")"
  export CARGO_TARGET_DIR="$preview_cache/build" AETHER_PLUGIN_OUTPUT="$preview_cache/plugins"
  export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
  universal_targets=()
fi
target_directory="${CARGO_TARGET_DIR:-target}"
require_universal_binary() {
  local binary="$1" architectures
  architectures="$(lipo -archs "$binary")"
  if [[ " $architectures " != *" arm64 "* || " $architectures " != *" x86_64 "* ]]; then
    printf 'Expected arm64 and x86_64 in %s, found: %s\n' "$binary" "$architectures" >&2
    return 1
  fi
}
check_universal_macho_tree() {
  local root="$1" binary architectures invalid=0
  while IFS= read -r -d '' binary; do
    if ! architectures="$(lipo -archs "$binary" 2>/dev/null)"; then
      continue
    fi
    if [[ " $architectures " != *" arm64 "* || " $architectures " != *" x86_64 "* ]]; then
      printf 'Missing arm64 or x86_64 slice: %s (%s)\n' "$binary" "$architectures" >&2
      invalid=1
    fi
  done < <(find -L "$root" -type f -print0)
  (( invalid == 0 ))
}
if (( ${#universal_targets[@]} )); then
  for target in "${universal_targets[@]}"; do
    target_libdir="$(rustc --print target-libdir --target "$target" 2>/dev/null || true)"
    if [[ -z "$target_libdir" || ! -d "$target_libdir" ]]; then
      printf 'AETHER_UNIVERSAL=1 requires Rust target %s; install it with: rustup target add %s\n' "$target" "$target" >&2
      exit 1
    fi
  done
  if ! check_universal_macho_tree vendor/Sparkle/Sparkle.framework; then
    printf 'AETHER_UNIVERSAL=1 requires every Sparkle.framework Mach-O binary to contain arm64 and x86_64.\n' >&2
    exit 1
  fi
fi
python3 scripts/build-plugins.py
python3 scripts/build-icon-packages.py --check
if (( ${#universal_targets[@]} )); then
  for target in "${universal_targets[@]}"; do
    cargo build --profile "$profile" --locked --target "$target" -p aether-gpui -p aether-plugin-host
  done
else
  cargo build --profile "$profile" --locked -p aether-gpui -p aether-plugin-host
fi
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$app/Contents/Frameworks"
if (( ${#universal_targets[@]} )); then
  lipo -create \
    "$target_directory/aarch64-apple-darwin/$artifact_directory/aether-gpui" \
    "$target_directory/x86_64-apple-darwin/$artifact_directory/aether-gpui" \
    -output "$app/Contents/MacOS/aether-gpui"
  lipo -create \
    "$target_directory/aarch64-apple-darwin/$artifact_directory/aether-plugin-host" \
    "$target_directory/x86_64-apple-darwin/$artifact_directory/aether-plugin-host" \
    -output "$app/Contents/MacOS/aether-plugin-host"
  require_universal_binary "$app/Contents/MacOS/aether-gpui"
  require_universal_binary "$app/Contents/MacOS/aether-plugin-host"
else
  cp "$target_directory/$artifact_directory/aether-gpui" "$app/Contents/MacOS/aether-gpui"
  cp "$target_directory/$artifact_directory/aether-plugin-host" "$app/Contents/MacOS/aether-plugin-host"
fi
mkdir -p "$app/Contents/Resources/Plugins"
python3 - "$app/Contents/Resources/Plugins" "${AETHER_PLUGIN_OUTPUT:-plugins/code}" <<'PY'
import json, pathlib, shutil, sys
source = pathlib.Path(sys.argv[2])
output = pathlib.Path(sys.argv[1])
catalog = json.loads((source / 'catalog.json').read_text(encoding='utf-8'))
for entry in catalog['packages']:
    name = entry['file']
    if pathlib.Path(name).name != name or not name.endswith('.aether-plugin'):
        raise SystemExit('Unsafe bundled plugin filename')
    shutil.copy2(source / name, output / name)
shutil.copy2(source / 'catalog.json', output / 'catalog.json')
(output / 'Themes').mkdir()
shutil.copy2('plugins/themes/chinese-elegance-v2.json', output / 'Themes')
(output / 'Materials').mkdir()
for name in ['native-glass.json', 'wallpaper-refraction.json', 'toolbar-glass.json']:
    shutil.copy2(pathlib.Path('plugins/materials') / name, output / 'Materials' / name)
(output / 'Skins').mkdir()
for name in ['mulan.json', 'qingyu.json', 'yehang.json', 'zhuxu.json']:
    shutil.copy2(pathlib.Path('plugins/skins') / name, output / 'Skins' / name)
(output / 'Discover').mkdir()
shutil.copy2('examples/skins/finder-classic.json', output / 'Discover')
(output / 'Menus').mkdir()
shutil.copy2('plugins/menus/system-context-menu.json', output / 'Menus/system-context-menu.json')
(output / 'Languages').mkdir()
for language in ('fr', 'ru', 'ja', 'ko', 'de'):
    shutil.copy2(f'plugins/languages/{language}.json', output / f'Languages/{language}.json')
(output / 'Icons').mkdir()
shutil.copy2('plugins/icons/soft-color.json', output / 'Icons/soft-color.json')
(output / 'Integrations').mkdir()
shutil.copy2('plugins/integrations/finder-services.json', output / 'Integrations/finder-services.json')
PY
cp packaging/macos/Info.plist "$app/Contents/Info.plist"
cp packaging/macos/icon.icns "$app/Contents/Resources/icon.icns"
cp LICENSE THIRD_PARTY_NOTICES.md "$app/Contents/Resources/"
service="$app/Contents/Resources/FinderServices/Aether Finder Services.service"
mkdir -p "$service/Contents/MacOS" "$service/Contents/Resources"
if (( ${#universal_targets[@]} )); then
  xcrun clang -fobjc-arc -O2 -arch arm64 -arch x86_64 -framework Cocoa \
    -o "$service/Contents/MacOS/aether-finder-service" packaging/macos/finder-service/helper.m
  require_universal_binary "$service/Contents/MacOS/aether-finder-service"
else
  xcrun clang -fobjc-arc -O2 -framework Cocoa -o "$service/Contents/MacOS/aether-finder-service" packaging/macos/finder-service/helper.m
fi
cp packaging/macos/finder-service/Info.plist "$service/Contents/Info.plist"
for language in en zh-Hans fr ru; do
  mkdir -p "$service/Contents/Resources/$language.lproj"
  cp "packaging/macos/finder-service/Resources/$language.lproj/ServicesMenu.strings" "$service/Contents/Resources/$language.lproj/ServicesMenu.strings"
done
python3 - "$service/Contents/Info.plist" "${AETHER_BUILD_NUMBER:-1}" <<'PY'
import pathlib, plistlib, sys
path = pathlib.Path(sys.argv[1])
build = sys.argv[2]
if not build.isdecimal() or int(build) < 1:
    raise SystemExit('AETHER_BUILD_NUMBER must be a positive integer')
info = plistlib.loads(path.read_bytes())
info['CFBundleVersion'] = build
path.write_bytes(plistlib.dumps(info))
PY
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
    info.update(SUFeedURL=feed, SUPublicEDKey=public_key, SUEnableAutomaticChecks=False,
                SUAutomaticallyUpdate=False, SURequireSignedFeed=True,
                SUVerifyUpdateBeforeExtraction=True)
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
  codesign --force --options runtime --timestamp --sign "$AETHER_SIGNING_IDENTITY" "$service/Contents/MacOS/aether-finder-service"
  codesign --force --options runtime --timestamp --sign "$AETHER_SIGNING_IDENTITY" "$service"
  codesign --force --options runtime --timestamp --entitlements packaging/macos/PluginHost.entitlements --sign "$AETHER_SIGNING_IDENTITY" "$app/Contents/MacOS/aether-plugin-host"
  codesign --force --options runtime --timestamp --entitlements packaging/macos/Entitlements.plist --sign "$AETHER_SIGNING_IDENTITY" "$app"
else
  codesign --force --sign - "$service/Contents/MacOS/aether-finder-service"
  codesign --force --sign - "$service"
  codesign --force --entitlements packaging/macos/PluginHost.entitlements --sign - "$app/Contents/MacOS/aether-plugin-host"
  codesign --force --entitlements packaging/macos/Entitlements.plist --sign - "$app"
fi
codesign --verify --deep --strict "$app"
rm -rf "$output_app"
mv "$app" "$output_app"
rm -f "$output_directory/Aether Explorer GPUI.dmg"
if [[ "$output_app" != /* ]]; then
  output_app="$PWD/$output_app"
fi
printf 'Built: %s\n' "$output_app"
