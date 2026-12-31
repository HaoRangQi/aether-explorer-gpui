<p align="center">
  <a href="README.md">简体中文</a> · <strong>English</strong>
</p>

<p align="center">
  <img src="packaging/macos/icon.png" width="88" height="88" alt="Aether Explorer icon">
</p>

<h1 align="center">Aether Explorer GPUI</h1>

<p align="center">
  A native file manager for macOS and Windows with dual panes, pinyin search, and batch transfers.<br>
  <strong>Windows x64 preview: some features have compatibility issues or are incomplete.</strong>
</p>

<p align="center">
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v1.0.1-beta"><img src="https://img.shields.io/badge/release-1.0.1--beta-176B87" alt="Community release 1.0.1-beta"></a>
  <a href="#quick-start"><img src="https://img.shields.io/badge/macOS_12%2B-Windows_x64-475569" alt="macOS 12+ and Windows x64"></a>
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml"><img src="https://github.com/HaoRangQi/aether-explorer-gpui/actions/workflows/ci.yml/badge.svg" alt="Build and checks"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MITNC--1.1-167C6B" alt="MITNC-1.1 license"></a>
</p>

<p align="center">
  <strong><a href="https://haorangqi.github.io/aether-explorer-gpui/?lang=en">Project website</a></strong> ·
  <a href="#quick-start">Download</a> ·
  <a href="#features">Features</a> ·
  <a href="docs/usage.en.md">User&nbsp;guide</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="https://github.com/HaoRangQi/aether-explorer-gpui/issues">Report&nbsp;an&nbsp;issue</a>
</p>

![Dual panes on macOS with a project list and landscape thumbnails (Chinese interface)](site/assets/screens/feature-bigscreen-dual.webp)

## Quick start

Community release [v1.0.1-beta](https://github.com/HaoRangQi/aether-explorer-gpui/releases/tag/v1.0.1-beta) was built from `a313ed9`. Choose one package for your system and verify its SHA-256 before installing. Do not open a package if the checksum differs.

| Platform | Package |
| --- | --- |
| macOS 12+ (Apple silicon / Intel) | **[DMG](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-build5.dmg)** |
| Windows x64 (preview) | **[Portable ZIP](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-windows-x64.zip)** |

<details>
<summary>SHA-256 files, alternate Mac ZIP and build details</summary>

- Mac: [DMG checksum](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-build5.dmg.sha256) · [alternate ZIP](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-build5.zip) · [ZIP checksum](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-build5.zip.sha256)
- Windows: [portable ZIP checksum](https://github.com/HaoRangQi/aether-explorer-gpui/releases/download/v1.0.1-beta/Aether-Explorer-GPUI-1.0.1-beta-windows-x64.zip.sha256)

The Universal package is `1.0.1-beta / build 5`. It is ad-hoc signed, with no Developer ID signature or Apple notarization. `build5` is the Mac build number. The [full release notes](docs/releases/1.0.1-beta.md) list every SHA-256 and the known limitations.

</details>

> **Upgrading?** Quit Aether, keep the old app and [back up the entire data folder](#moving-settings-or-backing-up-the-whole-profile). Aether migrates the database on first launch and keeps your enabled and disabled plugins as they were.

### macOS · Apple Silicon and Intel

Download the DMG checksum from the details above and keep it beside the DMG, then run this command. Once it reports `OK`, open the DMG and drag `Aether Explorer GPUI.app` into Applications.

```sh
shasum -a 256 -c Aether-Explorer-GPUI-1.0.1-beta-build5.dmg.sha256
```

For a manual install, use the Mac ZIP and its checksum from the details above **instead of the DMG**. Change `.dmg.sha256` to `.zip.sha256` in the command, then extract the verified app and drag it into Applications.

If macOS blocks the first launch, verify the source and checksum before allowing it in System Settings → Privacy & Security.

**Build 5 includes the [macOS Trash fix](docs/evidence/2026-12-25-community-and-draft.md#r1macos-废纸篓交接与失败恢复).** Aether stages items on the same volume and checks their identity again before handing them to macOS. If the handoff is unsafe, Aether stops instead of deleting anything permanently. If the original path is taken, look in **History** for a recovery location.

Use **Settings → About → Check for updates** for community updates. Sparkle verifies the archive and feed with Ed25519. The Universal package includes both architectures. Launch on an Intel Mac remains untested.

<details>
<summary>Install the latest community build from a checkout</summary>

Older installers use a retired download URL. Use the [installer from develop](https://github.com/HaoRangQi/aether-explorer-gpui/blob/develop/scripts/install-community.sh), quit Aether, then run this from the repository root:

```sh
bash scripts/install-community.sh
```

The script finds the latest Mac ZIP in the update feed and downloads its matching checksum. It verifies the SHA-256 and app signature before installing into `/Applications`. It backs up the existing app for rollback. Pass `--dir` to choose another directory or `--no-open` to skip launch.

</details>

### Windows x64 · Portable preview

Requires Direct3D 11 and the Microsoft Visual C++ 2015–2022 Redistributable (x64). The package is unsigned. Open PowerShell in the download folder and compare the resulting `Hash` with the matching `.sha256` file:

```powershell
Get-FileHash .\Aether-Explorer-GPUI-1.0.1-beta-windows-x64.zip -Algorithm SHA256
```

After verification, **extract the entire archive to a writable folder** and run `aether-gpui.exe`. Keep `aether-plugin-host.exe`, `plugins/`, `LICENSE` and `THIRD_PARTY_NOTICES.md` alongside it. There is no installer or auto-updater. To update, quit Aether and extract the entire new archive into a separate folder. Do not replace just the EXE.

**Some features have compatibility issues or are incomplete.** Expand regular folders on local fixed drives. Only PowerShell supports terminal startup commands and scripts. Open PDFs, audio and video in your default apps. Use Safely Remove Hardware in Windows to eject drives. Desktop workflows remain untested. See the [Windows guide](docs/windows.md).

## Features

Aether Explorer is built with Rust, GPUI Kit, and Material Design 3. Browsing, organizing, and previewing local files require no AI or remote service. The examples below use macOS. Screenshots show the Chinese interface.

**A fresh profile starts with all plugins off.** Default icons, Chinese and English are built in. To try effects like the glass toolbar, choose a package under **Settings → Plugins → Official**. Installing a plugin enables it by default. Code plugins list their permissions for review before installation.

### Organize two folders side by side

To sort photos from Downloads into a project folder:

1. Click the arrow next to the pane icon in the toolbar and choose **Side by side**. Open Downloads on the left and the destination on the right. Each pane keeps its own view, search, selection, history, and scroll position.
2. In the left pane, press `⌘2` for a grid of image and video thumbnails. Select a file and press Space for Quick Look. The right pane can stay in List view.
3. Click Copy or Move at the bottom of the left pane. The destination defaults to the opposite folder. Check the direction and path before submitting. The task list shows completed items, bytes transferred, and recently finished tasks.

**Need more folders in view?** Choose from 12 layouts with up to four panes. With three or four panes, click Copy or Move in the pane header, then choose the destination pane. Press `⌘4` to collapse or restore the last split layout in this tab.

**Collecting files from several folders?** Select files and choose **Add to file tray…** at the bottom or in the context menu. Leave the first name blank to create a default tray, or name trays by project. Click **Done** to keep collecting. At the destination, open **File trays**, check the trays and review the path before copying or moving. Clearing a tray leaves the originals in place. [See an example](docs/usage.en.md#first-steps).

| Grid view | Wallpaper refraction in Liquid Glass |
| --- | --- |
| ![Landscape thumbnails in a dark grid](site/assets/screens/hero-03-views-grid.webp) | ![Mountain wallpaper behind the translucent sidebar and file list](site/assets/screens/hero-05-glass-desktop.webp) |

### Find files without losing your place

- **Jump by name.** Focus the file area and type `xm` or `xiangmu` for 项目说明, or `cq` or `chongqing` for 重庆. Literal prefixes take priority. Keep pauses between letters under a second, or repeat a letter to cycle. The current sort and filters stay in place.
- **Browse by folder.** Press `⌘3` for Miller columns. Click a folder to open the next column. Press `⌘K` to jump to favorites, recent locations or open tabs. Use `⌘L` to enter an absolute path or a path starting with `~/`.
- **Return to a frequent folder.** Double-click the address bar pencil or press `⌘L` to select the path. Type a folder name, pinyin initials or part of a path, then press `Tab` to complete it. Suggestions learn from local visits. Pin folders you want to keep at the top.
- **Peek inside a folder in List.** Press `⌘1` on a Mac’s internal drive or `Ctrl+1` on a local fixed drive in Windows. Click the arrow beside a folder. Indented items are for browsing only. Double-click the folder to enter it before checking items inside. [How selection works](docs/usage.en.md#expand-folders-in-list).
- **Check items at the same level.** When checkboxes are visible, clicking a name or icon moves focus. Only the box toggles the checkmark. Hold `Shift` and click a second checkbox to select a range.
- **Organize by tag.** Assign colors or custom tags from the file menu. Home shows seven color tags, All tags, drive capacity, and recent items. Removing a recent entry keeps the original file.
- **Separate projects.** Duplicate a tab from its context menu to keep its folder and view. Drag a tab out to make a window or drag a window onto another tab bar to merge it. Group tabs, collapse groups, or switch to a vertical tab bar.

### Copy, compress, and undo

Copies, cut-and-paste operations, and drops start once checks pass. For name conflicts, choose Keep both, Skip, Replace, or Cancel for that operation. **Moving across volumes copies the files and keeps the originals.** Check the result before removing anything.

**Create your first ZIP:**

1. Open **Settings → Plugins → Official**. Find the ZIP compression plugin (ZIP 压缩), review its permissions, then install and enable it.
2. Under **ZIP archive provider**, click **Use for ZIP** and confirm. Installing the plugin alone does not select it.
3. Return to your files and reopen the compression dialog. Check the provider and name before submitting. A single file gets a `.zip` suffix by default. If confirmation is disabled, click **Choose archive plugin** to check the provider.

When extracting into the current folder, choose Keep both, Skip, or Replace for conflicting names. Previewing the contents of a ZIP is separate from creating one.

**Undo and deletion.** Once the task finishes, press `⌘Z` in the file area. Undo applies to the most recent copy, creation, rename, reversible move, or Trash operation with a valid system restore receipt. If the original path is occupied, restoration stops without overwriting the new item.

- Move to Trash runs immediately. Permanent deletion is off by default and requires a separate confirmation each time you use it.
- Overwritten data, permanent deletions, and Trash records without a receipt cannot be undone in the app. If the most recent operation is irreversible, Aether explains why rather than undoing an earlier operation.

### Customize your workspace

- **Frequent settings.** The Frequent section starts hidden. Revisit categories and up to four will appear the next time you open Settings.
- **Themes and zoom.** Follow the system by default, choose light or dark, or schedule changes by local time. Light and dark modes keep separate palettes. List and Grid zoom from 50% to 200%; Columns from 70% to 200%.
- **Wallpaper and glass.** Choose a local image or URL in **Settings → Appearance → Wallpaper & background**. Install Native glass or Wallpaper refraction, then enable Liquid Glass and select the source in **Surface material**. Native glass depends on system support. Refraction requires wallpaper to be on.
- **Icons, colors, and languages.** Default icons, Chinese, and English are built in. Optional packs include Soft color icons, ten palettes in Chinese Elegance 2.0, and French, Russian, Japanese, and Korean translations.
- **Toolbar and shortcuts.** In **Settings → Features**, drag toolbar entries to reorder them, record shortcuts, and check conflicts. Hiding a toolbar entry moves it to **More file operations** and keeps its shortcut active.

### Work with Finder, terminals, and network locations

- **Finder:** Install and enable the official plugin in **Settings → System → Finder services** and turn on **Add to Finder services**. In Finder, select files and choose **Services → Show in Aether**.
- **Terminal:** Open the current folder or a selected file’s containing folder from the file menu. You can choose a terminal and startup scripts. Review each script’s source and contents before enabling it.
- **Quick terminal switching:** Right-click or hold the toolbar icon to select another app. Each terminal has [its own startup commands and scripts](docs/usage.en.md#configure-terminal-startup-scripts). Switching runs nothing.
- **SMB:** Choose Connect to server in **Remote access** and enter `smb://server` or `smb://server/share`. macOS handles authentication and mounting. Each share opens in its own tab. Authentication and reconnection on a real NAS still need validation.
- **SFTP, FTP, and WebDAV:** Browsing is read-only. Requests go to the server you select.
- **Quick reconnect:** Connect to server shows saved connections first, ordered by last use or save. Search by name, address, username or protocol. Press Return to connect when there’s one match. See the [user guide](docs/usage.en.md).

## Keyboard shortcuts (macOS)

| Shortcut | Action |
| --- | --- |
| `⌘T` | New tab |
| `⌘N` | New window (default for new profiles) or tab, depending on your multi-window preference |
| `⌘⇧N` | New window |
| `⌘⇧T` | Restore a closed tab |
| `⌘K` | Quick jump |
| `⌘⇧R` | Open Smart Actions |
| `⌘Z` | Undo the latest file operation, explain if unavailable, or undo text inside an input |
| `⌘L` | Edit the current location |
| `⌘1` / `⌘2` / `⌘3` | List / Grid / Miller columns |
| `⌘4` | Collapse or restore the split layout (side by side on first use with the original skin) |
| `Tab` / `⇧Tab` | Switch the active pane while the file area is focused |
| `Space` | Quick Look for the selected file |
| `⌘⇧.` | Toggle hidden files |
| `⌘,` | Open settings |
| `⌘F` | Search the current folder, or search settings while in Settings |
| `⌘F` or `⌘K` → `s::wallpaper` | [Find settings or instructions](docs/usage.en.md#jump-to-settings-from-files-development-branch). Choose with `↑` `↓`, then press `Enter` (development branch) |
| `+` / `-` or `⌘` + scroll | Zoom the current file view |

**Settings → Operation guide** covers 15 topics and lists your current shortcut bindings at the end. See the [user guide](docs/usage.en.md) for folder selection, tab groups, terminal scripts, and restoring preferences.

**Save text and track tasks.** Right-click empty space in a local folder to save clipboard text as a TXT file. When multiple tasks are active, check combined progress or stop them all in Tasks. Drag the lower-left corner of the panel to make long filenames easier to read. See the [pre-release review](docs/evidence/feature-coverage.md) for window restoration, folder size estimates and diagnostics.

## Smart Actions and privacy

Press `⌘⇧R` in the file area or choose **Smart Actions** from the toolbar or the macOS **File** menu. These actions work without a model:

- **Smart Organize:** Select files before opening the dialog. The **After** preview shows the destination folders and what stays put. Open a folder to check its contents, or use **Destinations** to reassign files, rename new folders, or uncheck a group or individual file. **By type** skips files whose names are taken at the destination. With nothing selected, the scope includes all items eligible for renaming in the filtered list, even those off screen.
- **Smart Find:** Try “Videos modified last month over 100 MB.” Click a filter chip to add or remove a condition. The search covers the current local list, not subfolders. **Organize matches** replaces the original scope with all matching files and opens a preview. It doesn’t move anything yet.
- **Folder tools (development branch):** Save searches across panes, choose which duplicate to keep, or compare folders and copy only new items.
- **App actions:** Preview **List left, grid right** or change hidden file visibility, then choose **Apply changes**. **Install and manage plugins** opens the plugin manager for permission review without enabling anything.

To number photos, choose **Smart Organize → Batch rename**. Enter `Trip_`, select `001` and click **Preview changes** to see `Trip_001.jpg`. Numbering starts at 1 in the current order and preserves extensions. Edit individual names or uncheck a file without renumbering the rest. If a name conflicts, change it or the prefix and preview again.

Check the paths, selected changes and file count before proceeding. A Smart Organize batch can have up to 5,000 candidates, but a plan can have only 500 steps, including folder creation. **History** shows results and offers undo for supported operations. [See worked examples](docs/usage.en.md#smart-actions).

**To use a model**, select a provider and model in **Settings → AI providers** and save. New entries default to Ollama. For third-party models, use **Connect to Magpie gateway**. **Send and preview** sends the request immediately. The later confirmation controls local changes only.

- **Smart Organize → Describe with AI:** The request includes your instructions, names, types, full paths and destination folder paths, not file contents. With no selection or when working from search results, you must opt in to sending details of all items in scope. Moving items to Trash also requires a separate count confirmation.
- **App actions → Customize appearance with AI:** The request includes your instruction and the current theme mode, font size, font weight and wallpaper URL, not a file list. Try “Use dark mode, size 16, and bolder text.” Only those four settings can change. Supported values include 12–20 px, weights of 300–700 and HTTP(S) wallpaper URLs. A preview may download the wallpaper.

Editing the request or switching sections invalidates the plan. Aether backs up settings before applying AI changes. **Settings history** lets you export the prior configuration or undo just the affected fields. A later edit to the same field produces a conflict.

If you enable an [AI codec plugin](docs/plugins/ai-codecs.md), it can also read prompts and successful responses.

## Data, backups, and test profiles

**Default macOS locations**

- Database: `~/Library/Application Support/com.aether.explorer.gpui/aether.sqlite3`
- Cache: `~/Library/Caches/com.aether.explorer.gpui/`
- Logs: `~/Library/Logs/Aether Explorer GPUI/`
- Credentials: macOS Keychain, service `com.aether.explorer.gpui`

Windows stores `aether.sqlite3`, `cache/` and `logs/` under `%LOCALAPPDATA%\com.aether.explorer.gpui` and uses Windows Credential Manager for secrets.

### Moving settings or backing up the whole profile?

- **Transfer preferences**: Export JSON from **Settings → Files**. It includes terminal history, scripts, shortcut overrides, favorites, recent items, tags, and connection information. It excludes system credentials, file trays, and wallpaper images. Review private paths and commands before sharing. Re-enter secrets after import.
- **Back up offline**: Quit the app and copy the entire folder containing `aether.sqlite3`, including `plugins/` and `settings-wallpapers/`. The latter holds images needed for AI changes and undo. Back up your working files separately. System credentials are outside this folder.
- **Roll back**: Build 4 used schema 7. `1.0.1-beta` uses [schema 9](crates/aether-core/src/storage/migrations.rs). The automatic database backup before migration excludes plugin files and wallpaper images. Use the old app with a full pre-upgrade backup in a separate data folder. Do not open the migrated database with the old app. See [migration and recovery](docs/aegis/adr/implemented/feature/2026-12-04-ai-software-settings.md).

Settings export combines preferences and declarative plugin configuration. The database stores them separately in [`settings` and `plugin_registry`](crates/aether-core/src/storage/settings_io.rs). Copying just one table misses part of the configuration.

### Try a separate profile

Set `AETHER_GPUI_DATA_DIR` to an absolute path to keep the database, plugins, cache, and logs in a separate directory. **This is not a sandbox.** File operations still affect real files, and macOS Keychain is not isolated. A copied database may reference the same credentials. Use a fresh profile and copies of test files.

## Run from source (macOS)

Install [Xcode Command Line Tools](https://developer.apple.com/xcode/resources/), [rustup](https://rustup.rs/), and Python 3.11+. The repository pins Rust 1.99.1. Bundled plugins also need the Wasm target and `cargo-component`. For Windows, see the [native build guide](docs/windows.md).

For a first run, start from a checkout with a fresh profile and an empty test folder:

```sh
git clone --branch develop https://github.com/HaoRangQi/aether-explorer-gpui.git
cd aether-explorer-gpui
rustup target add wasm32-wasip1
cargo install cargo-component --version 0.21.1 --locked
preview="$(mktemp -d)" &&
  mkdir "$preview/files" &&
  AETHER_GPUI_DATA_DIR="$preview/data" ./scripts/run.sh --open "$preview/files"
```

Use copies in `$preview/files`. To run with your default profile later, use `./scripts/run.sh` or specify a starting folder:

```sh
./scripts/run.sh --open /path/to/folder
```

`run.sh` builds and starts an ad-hoc signed development app for the host architecture by default. It shares the community build’s bundle ID (`com.aether.explorer.gpui`) and default data folder.

### Build an application bundle

Choose one command. Creating a DMG also rebuilds the app:

```sh
./scripts/build-app.sh --preview  # Local preview; remove its temporary build cache on exit
./scripts/build-app.sh
./scripts/make-dmg.sh
```

Default outputs are `dist/Aether Explorer GPUI.app` and `dist/Aether Explorer GPUI.dmg`. Existing outputs are replaced. For a custom update feed, Developer ID signing, or notarization, follow the [release guide](docs/release.md) with a separate output directory and a new build number.

## Development and contributions

Report bugs and suggest improvements in [Issues](https://github.com/HaoRangQi/aether-explorer-gpui/issues), or send a Pull Request. For UI issues, include a screenshot, window size, and theme. For file operations, include reproduction steps and the expected result, with private paths and credentials removed.

Use `develop` for development and temporary `feature/*` or `fix/*` branches for larger changes. To inspect a published build, use the tag and commit in the [release notes](docs/releases/1.0.1-beta.md). For behavior changes, update the [design conventions](DESIGN.md) and [related documentation](docs/README.md).

Common checks:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-docs.py
```

The full `./scripts/check.sh` script clears Cargo build artifacts before and after the Rust checks. Run the commands above separately to keep your build cache.

<details>
<summary>Source layout and plugin development</summary>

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

</details>

<details>
<summary>Capture the native interface</summary>

```sh
cargo build --locked -p aether-gpui --features visual-test
profile="$(mktemp -d)" &&
  AETHER_GPUI_DATA_DIR="$profile" target/debug/aether-gpui --capture "$profile/home.png" --capture-page home
```

You can also pass `--open /path/to/fixtures`, with `--capture-mode grid|columns` or `--capture-page settings|history|storage`. These entry points require the `visual-test` feature. System permissions, input methods, and packaged application behavior have their own integration checks.

</details>

## Documentation

- [User guide](docs/usage.en.md) · [中文指南](docs/usage.md)
- [Delivery and validation status](docs/STATUS.md)
- [Documentation index](docs/README.md)
- [Plugin developer guide and public APIs](docs/plugins/README.md)
- [Product scope](PRODUCT.md) and [interface design](DESIGN.md)
- [Architecture decisions and implementation records](docs/aegis/README.md)
- [Native interaction and verification evidence](docs/evidence/README.md)

The technical documentation linked above is primarily in Chinese.

## License and acknowledgments

Original project work is licensed under the [MIT + No Capture License (MITNC-1.1)](LICENSE). Previously distributed versions retain their original terms. Upstream code, third-party components and assets, and the separately licensed SDK and examples keep their own terms. See the [third-party notices](THIRD_PARTY_NOTICES.md).

Thanks to [GPUI Kit](https://crates.io/crates/gpui-kit), [GPUI Kit Material](https://crates.io/crates/gpui-kit-material), and [Sparkle](https://sparkle-project.org/) for the underlying tools. File workflow research also drew on [Rustyfiles](https://github.com/gelenmedya/rustyfiles); the [research notes](docs/research/2026-12-01-rustyfiles.md) describe the choices made for Aether.
