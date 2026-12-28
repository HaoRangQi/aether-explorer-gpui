#!/bin/bash
# Install the ad-hoc signed community build from GitHub Releases.
#
# This verifies the SHA-256 and the bundle's code signature, but it does not
# claim that the build is Developer ID signed or Apple notarized.
set -euo pipefail

BUNDLE_ID="com.aether.explorer.gpui"
APP_NAME="Aether Explorer GPUI"
EXECUTABLE="aether-gpui"
RELEASES_URL="https://github.com/HaoRangQi/aether-explorer-gpui/releases"
DEFAULT_BASE_URL="$RELEASES_URL/latest/download"

usage() {
  cat <<'EOF'
Usage: bash scripts/install-community.sh [--dir DIR] [--no-open]

Downloads the latest Aether community build, verifies its SHA-256 and code
signature, and installs it in /Applications (or DIR).

This is an ad-hoc community build. macOS may require approval in
System Settings > Privacy & Security on first launch.
EOF
}

die() {
  printf 'Aether installer: %s\n' "$*" >&2
  exit 1
}

require_macos() {
  [[ "$(uname -s)" == Darwin ]] || die "Aether Explorer requires macOS."
}

base_url() {
  local value="${AETHER_INSTALL_BASE_URL:-$DEFAULT_BASE_URL}"
  value="${value%/}"
  if [[ "${AETHER_INSTALL_TESTING:-0}" == "1" ]]; then
    [[ "$value" == https://* || "$value" == file://* ]] \
      || die "Test download URL must use HTTPS or file."
  else
    [[ "$value" == https://* ]] || die "Download URL must use HTTPS."
  fi
  printf '%s\n' "$value"
}

download() {
  local base="$1" name="$2" output="$3"
  if [[ "$base" == file://* ]]; then
    /usr/bin/curl --fail --silent --show-error --location --retry 2 \
      "$base/$name" -o "$output"
  else
    /usr/bin/curl --fail --silent --show-error --location \
      --proto '=https' --tlsv1.2 --retry 2 "$base/$name" -o "$output"
  fi
}

archive_url() {
  local feed="$1" url version prefix
  local xpath='string(/rss[count(channel)=1]/channel[count(item)=1]/item[count(enclosure)=1]/enclosure/@url)'
  url="$(/usr/bin/xmllint --nonet --xpath "$xpath" "$feed" 2>/dev/null)" \
    || die "Could not read the release appcast."

  # 只接受本仓库发行脚本生成的版本化 Mac ZIP，标签和文件名必须匹配。
  url="${url//%2B/+}"
  version="${url#"$RELEASES_URL/download/v"}"
  version="${version%%/*}"
  prefix="$RELEASES_URL/download/v$version/Aether-Explorer-GPUI-$version-build"
  [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$ &&
     "$url" == "$prefix"* && "${url#"$prefix"}" =~ ^[1-9][0-9]*\.zip$ ]] \
    || die "Expected one versioned Aether macOS ZIP in the release appcast."
  printf '%s\n' "$url"
}

read_checksum() {
  local file="$1"
  local expected
  expected="$(awk 'NR == 1 { print $1 }' "$file")"
  [[ "$expected" =~ ^[[:xdigit:]]{64}$ ]] || die "Release checksum is malformed."
  printf '%s\n' "$expected" | tr '[:upper:]' '[:lower:]'
}

verify_checksum() {
  local archive="$1" expected="$2"
  local actual
  actual="$(/usr/bin/shasum -a 256 "$archive" | awk '{ print $1 }')"
  [[ "$actual" == "$expected" ]] || die "SHA-256 verification failed; existing app was not changed."
}

verify_app() {
  local app="$1"
  [[ -d "$app" && ! -L "$app" ]] || die "Release does not contain a regular application bundle."
  [[ -f "$app/Contents/Info.plist" ]] || die "Application Info.plist is missing."
  [[ "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Contents/Info.plist" 2>/dev/null)" == "$BUNDLE_ID" ]] \
    || die "Release has an unexpected bundle identifier."
  /usr/bin/codesign --verify --deep --strict "$app" \
    || die "Application code signature verification failed."
}

find_app() {
  local root="$1"
  local app="" count=0
  while IFS= read -r candidate; do
    [[ -L "$candidate" ]] && die "Release contains a symbolic-link application."
    count=$((count + 1))
    app="$candidate"
  done < <(/usr/bin/find "$root" -type d -name "$APP_NAME.app" -print)
  [[ "$count" -eq 1 ]] || die "Release must contain exactly one $APP_NAME.app."
  printf '%s\n' "$app"
}

cleanup() {
  local status=$?
  if [[ "${INSTALL_DONE:-0}" == "0" && "${INSTALL_STARTED:-0}" == "1" ]]; then
    /bin/rm -rf "${TARGET:-}"
    if [[ -n "${BACKUP:-}" && -d "$BACKUP" ]]; then
      /bin/mv "$BACKUP" "${TARGET:-}"
    fi
  fi
  [[ -z "${TEMP:-}" ]] || /bin/rm -rf "$TEMP"
  exit "$status"
}

main() {
  local install_dir="/Applications"
  local open_app=1
  local base url name archive checksum unpacked staged_app version

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --dir)
        [[ $# -ge 2 ]] || die "Missing directory after --dir."
        install_dir="$2"
        shift 2
        ;;
      --no-open)
        open_app=0
        shift
        ;;
      --help|-h)
        usage
        return 0
        ;;
      *)
        die "Unknown option: $1"
        ;;
    esac
  done

  require_macos
  mkdir -p "$install_dir"
  [[ -w "$install_dir" ]] || die "Install directory is not writable: $install_dir"
  install_dir="$(cd "$install_dir" && pwd -P)"

  TARGET="$install_dir/$APP_NAME.app"
  local backup_dir="$install_dir/.Aether-backups"
  if [[ -L "$TARGET" || ( -e "$TARGET" && ! -d "$TARGET" ) ]]; then
    die "Refusing to replace a non-directory or symbolic-link application."
  fi
  if [[ -e "$TARGET" ]]; then
    verify_app "$TARGET"
  fi
  if [[ -L "$backup_dir" || ( -e "$backup_dir" && ! -d "$backup_dir" ) ]]; then
    die "Backup path must be a regular directory."
  fi
  if [[ -e "$TARGET" ]] && pgrep -f "$TARGET/Contents/MacOS/$EXECUTABLE" >/dev/null 2>&1; then
    die "Please quit Aether Explorer before installing."
  fi

  TEMP="$(mktemp -d "${TMPDIR:-/tmp}/aether-community-install.XXXXXX")"
  trap cleanup EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM

  base="$(base_url)"
  printf 'Downloading the latest Aether community build...\n'
  download "$base" appcast.xml "$TEMP/appcast.xml"
  url="$(archive_url "$TEMP/appcast.xml")"
  # 只查询一次 Latest，确保切换版本时包与摘要仍来自同一个标签。
  if [[ "$base" == "$DEFAULT_BASE_URL" ]]; then
    base="${url%/*}"
  fi
  name="${url##*/}"
  archive="$TEMP/$name"
  checksum="$archive.sha256"
  download "$base" "$name.sha256" "$checksum"
  download "$base" "$name" "$archive"
  verify_checksum "$archive" "$(read_checksum "$checksum")"

  unpacked="$TEMP/unpacked"
  mkdir -p "$unpacked"
  /usr/bin/ditto -x -k "$archive" "$unpacked"
  staged_app="$(find_app "$unpacked")"
  verify_app "$staged_app"

  BACKUP=""
  if [[ -e "$TARGET" ]]; then
    mkdir -p "$backup_dir"
    BACKUP="$backup_dir/$APP_NAME-$(date +%Y%m%d-%H%M%S)-$$.app"
    INSTALL_STARTED=1
    /bin/mv "$TARGET" "$BACKUP"
  else
    INSTALL_STARTED=1
  fi

  # Test-only failure injection, never active in a normal installation.
  if [[ "${AETHER_INSTALL_TESTING:-0}" == "1" && -n "${AETHER_INSTALL_TEST_FAIL_AFTER_BACKUP:-}" ]]; then
    die "Injected failure after backup."
  fi

  /usr/bin/ditto --noextattr --norsrc "$staged_app" "$TARGET"
  verify_app "$TARGET"
  INSTALL_DONE=1

  version="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$TARGET/Contents/Info.plist")"
  printf 'Installed Aether Explorer %s: %s\n' "$version" "$TARGET"
  [[ -z "$BACKUP" ]] || printf 'Previous version saved: %s\n' "$BACKUP"
  if [[ "$open_app" == "1" ]]; then
    /usr/bin/open "$TARGET"
  fi
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  main "$@"
fi
