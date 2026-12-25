<p align="center">
  <a href="README.md">简体中文</a> · <strong>English</strong>
</p>

<p align="center">
  <img src="packaging/macos/icon.png" width="88" height="88" alt="Aether Explorer icon">
</p>

<h1 align="center">Aether Explorer GPUI</h1>

<p align="center">
  A native file workbench for macOS and Windows.<br>
  <strong>Windows x64 preview: some features have compatibility issues or are incomplete.</strong>
</p>

<p align="center">
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml"><img src="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml/badge.svg" alt="Build and checks"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MITNC--1.1-167C6B" alt="MITNC-1.1 license"></a>
</p>

<p align="center">
  <strong><a href="https://haorangqi.github.io/aether-explorer-gpui/?lang=en">Project website</a></strong> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#features">Features</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/issues">Report an issue</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/home-dark.png">
  <img src="docs/assets/readme/home-light.png" alt="Aether Explorer Home with color tags, drives, and recent items" width="100%">
</picture>

Built with Rust, GPUI Kit, and Material Design 3, Aether Explorer is for people who browse directories, organize files, and preview media every day. Dynamic color, light and dark themes, and adjustable density run throughout the workbench, keeping files, selections, and operation results in focus. The features below describe the macOS version. See the [Windows guide](docs/windows.md) for platform differences.

The project is currently a development preview. See [project status](docs/STATUS.md) for available features, development builds, and validation progress. This repository contains the GPUI version, with its own application identity and data directory.

## Features

- **Multiple views and independent dual panes.** Switch between a list, image grid, and Miller columns. Each pane keeps its directory, selection, search, history, and scroll position. Show, drag to reorder, and resize nine available list columns, including Last opened; missing opening records show `—`.
- **Tabs and multiple windows.** Duplicate a tab from its context menu to keep its location and view with independent navigation. Drag tabs to reorder them, drag a tab out into a window, or drag a window back onto another tab bar to merge it. Restore closed tabs when needed. Click the top “+” for a tab, or double-click it for a window.
- **Start from familiar places.** Eight compact Home tiles show seven color tags and All tags, followed by drives and single-line recent items. Successfully opened files join the recent list. Use `⌘K` to jump to favorites, recent locations, or open tabs.
- **Media previews and macOS integration.** See image and video thumbnails directly in the grid, inspect and copy file details, preview a selection with Quick Look, open the system share sheet, or open a directory in your terminal.
- **Finder services.** Install and enable the official plugin in Settings → System → Finder services, then turn on Add to Finder services. In Finder, choose Services → Show in Aether to send a selection to the app. Turning the switch off or disabling the plugin removes the service.
- **File organization workflows.** Copy, move, rename, create, and archive with conflict handling and an operation history. Named file trays keep local file references so you can collect items and transfer them together.
- **Real transfer feedback.** Copies, moves, and pastes share one task list with completed items, actual cumulative bytes, and an unknown-total state. Fast tasks remain in Recently finished; progress never invents a percentage.
- **Pinyin file location.** In the file area, type `xiangmu` or `xm` for 项目说明, or `chongqing` / `cq` for 重庆. Mixed Chinese, English and numeric names also match word starts. Literal prefixes take priority. Type within one second, or repeat a single letter to cycle. The matching file is selected and scrolled into view in the current sort and filter.
- **Appearance and custom colors.** Material Design 3 dynamic color, light and dark themes, fonts and weights, and independent zoom for each file view. Set an accent, save palettes, or fine-tune 15 colors for text, icons, backgrounds, and other elements, including background opacity. `⌘/Ctrl` + scroll zoom is on by default and can be disabled in Settings.
- **Wallpaper and Liquid Glass.** Choose a local image or image URL in Settings → Appearance → Wallpaper & background, adjust blur, or turn wallpaper off while keeping the image and settings. Install Native glass or Wallpaper refraction, then enable Liquid Glass and choose its source in Surface materials. Native glass depends on system support; wallpaper refraction needs wallpaper enabled.
- **Plugins and languages.** Default icons are built in; enable and select optional icon packs such as Soft color. Chinese Elegance is the only theme plugin currently exposed: it provides ten three-color palettes, with the first color as the main background and the other two as accents. More palettes is visible by default and explains how to enable a theme when none is available. Existing Chinese Colors settings are retained but hidden and inactive. Chinese and English are built in; official French, Russian, Japanese, and Korean language packs are available. Start third-party development in the [plugin developer guide](docs/plugins/README.md).
- **Settings navigation and toolbar.** Settings subitems start collapsed and expand into setting groups; search jumps to individual controls. Drag to reorder list columns and toolbar entries. Switching a toolbar entry off moves it into the always-visible More file operations menu.
- **Custom shortcuts and terminals.** Record shortcuts, check conflicts, and restore defaults in two columns on wide windows or one on narrow windows. Keep or remove custom terminal choices and edit, select, enable, or delete startup scripts row by row.
- **Optional remote access and AI.** Connect SMB shares through macOS and browse them in the app, or browse SFTP, FTP, and WebDAV directories in read-only mode. AI can propose file operations or changes to theme, font size, weight, and wallpaper. Review and confirm each plan; settings changes are backed up and can be undone.

File management uses local data by default. Removing tray references or recent records keeps the original files. Permanent deletion is off by default and requires a separate confirmation when enabled. Cross-volume “move” currently copies files and keeps the source; the result states what happened.

## Quick start

### Community install

[v0.0.1-draft](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft) is the only current community preview. It ships macOS `0.0.1-draft / build 4` (universal for Apple Silicon and Intel) and a Windows x64 portable package. Neither is a final distribution build, and Windows remains a development preview.

The [release notes and checksums](docs/releases/0.0.1-draft.md) correspond to `35447fc`. We verified both macOS architectures in the package but haven't tested launch on an Intel Mac or an automatic upgrade from public build 3 to build 4. The [macOS Trash handoff and recovery fix](docs/STATUS.md) in the local `develop` branch is not in this release.

**macOS 12+**: Download the DMG and its matching `.sha256` from the [release page](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v0.0.1-draft) or [project site](https://haorangqi.github.io/aether-explorer-gpui/?lang=en). Verify them in the same folder before opening the DMG and dragging the app into Applications. A ZIP is also available.

```sh
shasum -a 256 -c Aether-Explorer-GPUI-0.0.1-draft-build4.dmg.sha256
```

The community build is ad-hoc signed, has no Developer ID, and isn't notarized by Apple. If macOS blocks the first launch, confirm the download source and checksum, then allow it in System Settings → Privacy & Security. Don't bypass the warning for an unknown or mismatched package.

If you have a checkout, run the installer from its root. It uses the latest community release’s stable alias, verifies the checksum and signature, and supports rollback:

```sh
bash scripts/install-community.sh
```

It installs into `/Applications` by default; `--dir` selects another directory and `--no-open` skips launching the app. Community updates are signed with Sparkle Ed25519, which doesn't replace Apple notarization.

**Windows x64 (portable preview)**: Some features have compatibility issues or are incomplete. In-app previews for PDFs, audio, and video are limited. Open these files in your default apps and use Safely Remove Hardware in Windows to eject external drives.

Download `Aether-Explorer-GPUI-0.0.1-draft-windows-x64.zip` and its matching `.sha256`. Verify SHA-256, extract the entire archive, then run `aether-gpui.exe`. Keep `aether-plugin-host.exe`, `plugins/`, `LICENSE` and `THIRD_PARTY_NOTICES.md` in the same directory. The app requires Direct3D 11 and the Microsoft Visual C++ 2015–2022 Redistributable (x64). The portable package is unsigned and has no installer. To update, download the new package and replace the entire directory manually.

## Keyboard shortcuts (macOS)

| Shortcut | Action |
| --- | --- |
| `⌘T` | New tab |
| `⌘⇧N` | New window |
| `⌘⇧T` | Restore a closed tab |
| `⌘K` | Quick jump |
| `⌘Z` | Undo the latest file operation, explain if unavailable, or undo text inside an input |
| `⌘L` | Edit the current location |
| `⌘1` / `⌘2` / `⌘3` | List / Grid / Miller columns |
| `⌘4` | Toggle dual panes |
| `Tab` / `⇧Tab` | Switch the active pane while the file area is focused |
| `Space` | Quick Look for the selected file |
| `⌘⇧.` | Toggle hidden files |
| `⌘,` | Open settings |
| `⌘F` | Search the current folder, or search settings while in Settings |

With the file area focused, use `+` / `-` to zoom the current view, or use `⌘` + scroll. Wheel zoom is on by default and can be disabled in Settings → Appearance. Appearance groups List, Grid, and Columns settings, with sliders for zoom and dimensions. The list density slider keeps four levels: Relaxed, Normal, Compact, and Dense. Each view saves its own zoom and can be reset separately. Multi-window mode is on for new installations: `⌘N` opens a separate window, or a tab when this preference is off. Existing profiles keep their choice. The top “+” retains its single-click and double-click behavior.

`⌘`-click a folder to open it in a new tab, or `⌘`-double-click to open it in a new window. Single clicks wait for the system double-click interval; double clicks do not also create a tab. This works in List, Grid, Columns, sidebar folders and Home drives/recent folders. Use checkboxes or Shift-click to select folders; `⌘`-click still toggles file selection.

Settings → Operation guide covers browsing, tabs and windows, views and search, file operations, undo and deletion, dual panes, trays, previews, networking, terminals, AI, wallpaper and colors, backups and permissions in 15 expandable topics. Current shortcuts reads your actual bindings and links to shortcut customization. File menus place copy and transfer actions after the opening group, with selection commands near the bottom and no Selection heading.

### Find and customize settings

Search below the Settings heading using terms such as “wallpaper” or “font”. Results show their category. Click a result, or select it with the arrow keys and press Enter, to expand and reveal its control. Escape clears the search. Leaving Settings and returning in the same window preserves the category, expanded subitems, and scroll position.

Installed official language packs show their current version in Settings → Plugins → Official. When the bundled version differs, choose Install bundled version to replace the translations. App upgrades and bulk enabling keep installed translations until you choose that action. Select the interface language in Appearance → Typography & language.

Settings → Features & shortcuts → Toolbar controls the order of entries. Switching an entry off moves it into More file operations, where the feature remains available. Shortcuts keep working. More file operations is always shown and cannot be switched off.

Settings → Appearance → Context menu offers “MD menu (default)” and “System menu”. Installing or enabling a system menu plugin makes it available without changing your choice. Settings → System → Privacy & diagnostics keeps separate permission, diagnostics and Initial settings cards; “Restore initial settings…” is at the bottom of that page and reviews the reset scope before restoring preferences. Files on disk, favorites, tags, history, remote connections, saved workbench profiles and code plugins are kept.

Settings subitems start collapsed. Expand a category to browse setting groups and click a group to reach its section; use search for individual controls such as primary text or font size. Drag the leading handle to reorder list columns and toolbar entries, or drag a file list header to reorder columns. Changes save automatically. The macOS Dock menu offers a new window, a new tab, common locations, Quick Jump and Settings. File menu “Permanent deletion…” sits directly after “Move to Trash”, stays off by default and keeps its separate confirmation.

Restore built-in workbench in Settings → Plugins → Workbench profiles returns to the default composition. Restore initial settings resets broader preferences, including appearance, shortcuts, terminals, declarative plugins, and AI configuration.

### Arrange tabs and groups

Enable vertical tabs with the top-bar toggle or Appearance → Tab layout; horizontal tabs remain the default. The left tab bar can collapse to icons. Right-click a tab to create, join or leave a group. Group headers support renaming, color, folding, an explicit in-group new tab and ungrouping without closing tabs or deleting files. Drag members between groups or drag a header to move the entire group. Detach, merge and reopen preserve membership. `Ctrl+Tab` / `Ctrl+Shift+Tab` switches tabs and reveals their group. Layout preferences persist across restarts; groups and open tabs keep the existing process-local session lifetime.

Tab-switching shortcuts do not interrupt search, path or settings text inputs. Press Enter in the group name field to save; an invalid name keeps the editor open with an error. Escape cancels without changing the group.

### Set up shortcuts and terminal scripts

In Settings → Features & shortcuts, click a shortcut pill to record a combination. Restore one shortcut with its row button, or restore all defaults. Checked startup rows are combined into one terminal launch, with semicolons between simple commands and blank rows skipped. Once saved and enabled, they are displayed and run when opening the selected terminal, leaving an interactive prompt afterward. Custom Otty installations are supported. Script selection accepts any extension; scripts in the working directory appear as `./script-name`. On macOS, executable files run directly; non-executable text scripts use their shebang interpreter, or zsh without a shebang, without changing file permissions. Review every script's content and source yourself before enabling it. Imported scripts remain pending review; the app does not determine whether they are safe.

Custom terminal command and Terminal arguments in Files settings preserve older configurations; both run as commands. The order is Custom terminal command, Terminal arguments, then checked startup scripts. Enable terminal commands controls all three. For new configurations, manage commands as rows in Features & shortcuts → Terminal startup scripts.

### Organize files and recover changes

Right-clicking empty space preserves selected files and shows folder actions such as New, Paste, and Refresh. Right-click a file for file actions. Material and macOS menus use a more compact size. All nine list columns support ascending and descending header sorting; Last opened uses the app's opening records and shows `—` when none is available. Date sorting mixes files and folders; unknown sizes shown as `—` stay last in either direction. Paste is gray and disabled when the clipboard has no files. Preview and Show hidden files use a filled selected pill while enabled. Create and archive dialogs offer editable default names; a single-file archive defaults to `filename.zip` and runs when the name is submitted. Extraction supports Keep both, Skip, and Replace. Operation notices put successful results first and failures with their reason last in red. Hovering the close button pauses dismissal and progress; leaving resumes the remaining time.

External volumes in the sidebar lists mounted external drives using macOS device metadata, with Open and Refresh actions and an empty state when no drives are connected. System and recovery volumes, local snapshots, network mounts, and disk images are excluded. Storage retains the capacity overview for all volumes.

Copy, cut-and-paste, and drag-and-drop run directly after checking the files. Name conflicts show the source and destination with Keep both, Skip, Replace, and Cancel choices; a choice applies only to that operation. The destination field is an optional folder filter or path entry; leave it empty once a destination is selected. Move to Trash runs directly; permanent deletion requires a separate confirmation every time. `⌘Z` undoes copies, creation, renames, reversible moves, and Trash operations with a system restoration receipt. Restoration checks object identity and preserves both items if the original path is occupied. An irreversible latest operation reports why instead of undoing an older operation. Overwritten contents, permanent deletion, and older Trash records without a restoration receipt cannot be undone in the app.

### Connect to an SMB share

Under Remote access, choose Connect to server and enter `smb://server` or `smb://server/share`. macOS handles authentication, Keychain, and share selection. Multiple shares open in separate tabs and use the app's local browsing and file operations after mounting. Saved connections contain the address and username; the system manages passwords. Click a saved connection to mount it again. Isolated mount tests have passed; authentication and network compatibility with a real NAS still need validation.

## Change app settings with AI

Configure and explicitly select a provider in Settings → AI providers, then open the AI assistant from the toolbar. The default Files scope uses your current selection, or the visible items in the current directory when nothing is selected.

Ollama stays first and is selected for new providers. Connect to Magpie gateway is the recommended entry for third-party models. Refresh the service's model list, search the dropdown, and select one model. Refreshing a draft does not save configuration; changing the service address clears the model selection.

Switch to App settings and enter a request such as “Use dark mode, size 16, and bolder text.” Review the old → new values before confirming. Supported fields are theme mode, font size from 12–20px, font weight from 300–700, and HTTP(S) wallpaper image URLs. Editing the instruction or switching scope invalidates the previous plan.

The input starts at three rows, accepts Enter for newlines, and resizes using its lower-right handle. While waiting, one wave grows slowly from the left in an eight-second loop. It indicates activity; Reduce Motion holds it still.

Open Settings history in the assistant or operation history, or Settings history & undo under AI providers. Each record separates its status, timestamp, revisions, aligned before/after values, and actions. The selected tab follows the displayed content. Export the previous configuration or undo one change. Undo restores only the affected fields and preserves unrelated later preferences; it reports a conflict if an affected field has changed again.

## Run from source (macOS)

Install [Xcode Command Line Tools](https://developer.apple.com/xcode/resources/), [rustup](https://rustup.rs/), and Python 3.11+. The repository pins Rust 1.99.1. Bundled plugins also need the Wasm target and `cargo-component`. For Windows, see the [native build guide](docs/windows.md).

```sh
git clone --branch develop https://github.com/HaoRangQi/aether-explorer-gpui.git
cd aether-explorer-gpui
rustup target add wasm32-wasip1
cargo install cargo-component --version 0.21.1 --locked
./scripts/run.sh
```

Open a specific directory:

```sh
./scripts/run.sh --open /path/to/folder
```

`run.sh` builds and launches a development application bundle. By default, builds target the host architecture and use an ad-hoc signature for local development. Developer ID distribution also requires notarization and validation on the target systems.

### Build an application bundle

```sh
./scripts/build-app.sh
./scripts/make-dmg.sh
```

`build-app.sh` replaces `dist/Aether Explorer GPUI.app`. `make-dmg.sh` rebuilds it and creates `dist/Aether Explorer GPUI.dmg`. The full check script (`./scripts/check.sh`) clears the Cargo cache of build artifacts before and after checks; the build scripts do not. Follow the [release guide](docs/release.md) for a separate output directory and a new build number.

The application name is `Aether Explorer GPUI`, and its bundle ID is `com.aether.explorer.gpui`.

## Data and isolated profiles

| Data | Default macOS location |
| --- | --- |
| Application database | `~/Library/Application Support/com.aether.explorer.gpui/aether.sqlite3` |
| Cache | `~/Library/Caches/com.aether.explorer.gpui/` |
| Logs | `~/Library/Logs/Aether Explorer GPUI/` |
| Credentials | macOS Keychain, service `com.aether.explorer.gpui` |

Windows stores `aether.sqlite3`, `cache/` and `logs/` under `%LOCALAPPDATA%\com.aether.explorer.gpui` and uses Windows Credential Manager for secrets.

Set `AETHER_GPUI_DATA_DIR` to an absolute path for a separate data directory. Example on macOS:

```sh
AETHER_GPUI_DATA_DIR=/tmp/aether-gpui-preview ./scripts/run.sh
```

Preferences live in one Settings document in the database. Terminal history, script rows, and shortcut overrides travel in the same JSON import and export. Explicitly choose older settings to import them; the source is preserved and credentials must be entered again. Settings JSON excludes file trays and wallpaper images. For an offline backup, quit the app and copy the entire data directory, including the database, `plugins/` and `settings-wallpapers/`. The latter holds images needed for AI changes and undo.

The app uses [schema 7](crates/aether-core/src/storage/migrations.rs) and backs up older databases before migration. To roll back, restore a compatible backup in a separate directory and keep the upgraded data intact. Settings records and internal snapshots remain in the profile, with the latest 100 shown in the interface; file-history retention does not remove them. See [AI settings and recovery](docs/aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md) for migration and older-version recovery.

Remote connections and AI services are optional. When enabled, requests go to the services you configure. Secrets are kept in the platform credential store rather than settings JSON.

## Development and contributions

Report bugs and suggest improvements in [Issues](https://github.com/HaoRangQi/aether-explorer-gpui/issues), or send a Pull Request. For UI issues, include a screenshot, window size, and theme. For file operations, include reproduction steps and the expected result, with private paths and credentials removed.

The main application code is organized as follows. See the [plugin developer guide](docs/plugins/README.md) for the public SDK, CLI, and examples.

```text
crates/
├── aether-core              # Files, storage, tasks, and domain rules
├── aether-platform          # Platform facade
├── aether-platform-macos    # AppKit, Keychain, and system integration
├── aether-platform-windows  # Win32, Shell, and credentials
├── aether-plugin-protocol   # Plugin process protocol
├── aether-plugin-runtime    # Wasm component runtime
├── aether-plugin-host       # Out-of-process plugin host
└── aether-gpui              # UI, state, and native interaction checks
```

Use `develop` for development and temporary `feature/*` or `fix/*` branches for larger changes. To inspect a published build, use the tag and commit in the [release notes](docs/releases/0.0.1-draft.md). For behavior changes, update the [design conventions](DESIGN.md) and [related documentation](docs/README.md).

Common checks:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-docs.py
```

<details>
<summary>Capture the native interface</summary>

```sh
cargo build --locked -p aether-gpui --features visual-test
AETHER_GPUI_DATA_DIR=/tmp/aether-gpui-capture \
  target/debug/aether-gpui --capture /tmp/aether-home.png --capture-page home
```

You can also pass `--open /path/to/fixtures`, with `--capture-mode grid|columns` or `--capture-page settings|history|storage`. These entry points require the `visual-test` feature. System permissions, input methods, and packaged application behavior have their own integration checks.

</details>

## macOS update channels

The application integrates the [Sparkle](https://sparkle-project.org/) updater. Community builds use the fixed GitHub feed:

```text
https://github.com/HaoRangQi/aether-explorer-gpui/releases/latest/download/appcast.xml
```

Update archives and the appcast are signed with Sparkle Ed25519. The private key stays in Keychain; the public key is in `packaging/macos/community-release.json`. Community builds use no Developer ID and no Apple notarization, so the first install may still require the system prompt.

To maintain your own release channel, set both the feed and the Ed25519 public key:

```sh
export AETHER_GPUI_FEED_URL='https://your-release-host.example/appcast.xml'
export AETHER_GPUI_SPARKLE_PUBLIC_KEY='your-base64-Ed25519-public-key'
export AETHER_BUILD_NUMBER="${NEXT_BUILD:?Set a new build number}"
export AETHER_SIGNING_IDENTITY='Developer ID Application: Your Name (TEAMID)'
./scripts/build-app.sh
```

Replace these examples with your release configuration. Sparkle update signatures and Apple application signatures are managed separately. Signing tools are in `vendor/Sparkle/bin/`.

## Documentation

- [Delivery and validation status](docs/STATUS.md)
- [Documentation index](docs/README.md)
- [Plugin developer guide and public APIs](docs/plugins/README.md)
- [Product scope](PRODUCT.md) and [interface design](DESIGN.md)
- [Architecture decisions and implementation records](docs/aegis/README.md)
- [Native interaction and verification evidence](docs/evidence/README.md)

The detailed project documentation is currently written in Chinese.

## License and acknowledgments

Original project work is licensed under the [MIT + No Capture License (MITNC-1.1)](LICENSE). Previously distributed versions retain their original terms. Upstream code, third-party components and assets, and the separately licensed SDK and examples keep their own terms. See the [third-party notices](THIRD_PARTY_NOTICES.md).

Thanks to [GPUI Kit](https://crates.io/crates/gpui-kit), [GPUI Kit Material](https://crates.io/crates/gpui-kit-material), and [Sparkle](https://sparkle-project.org/) for the underlying tools. File workflow research also drew on [Rustyfiles](https://github.com/gelenmedya/rustyfiles); the [research notes](docs/research/2026-12-01-rustyfiles.md) describe the choices made for Aether.
