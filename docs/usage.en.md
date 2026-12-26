# Aether user guide

[Download and install](../README.en.md#quick-start) · [Keyboard shortcuts](../README.en.md#keyboard-shortcuts-macos) · [简体中文](usage.md)

The steps below use the default macOS shortcuts. If you changed them, check **Settings → Operation guide → Current shortcuts** for your bindings. Some Windows x64 features are incomplete or have compatibility issues. See the [Windows guide](windows.md).

## In source, not included in public build 4

- **Save clipboard text.** Copy plain text, right-click empty space in a local folder and choose **Paste as Text File…**. Keep the timestamped name or enter your own. Aether writes up to 8 MiB of UTF-8 text with line breaks intact. A name conflict never overwrites a file. Retrying uses the original text. Regular Paste and editing shortcuts are unchanged.
- **Track or stop tasks.** Tasks combines progress by byte count. If any total is unknown, it shows bytes processed instead. **Stop all** cancels the current queue and lets running tasks finish cleanup. It does not undo completed work.
- **Pick up where you left off.** The next launch fits the saved window within the primary display. Back and Forward restore your scroll position in a folder. Create a folder from an empty directory or clear an empty search in one click.
- **Inspect a file.** Preview a single local item to see available pixel dimensions, media duration and Unix mode bits. Turn off folder size estimates in Files to stop background estimates without disabling on-demand calculations in Preview.
- **Preview files in sequence.** Press `⌘I` in the file area, then use the arrow keys to change files. The panel slides in only when you open it. To skip transitions for Preview, Tasks, notifications and dual-pane focus, turn on **Reduce motion** under **Accessibility → Display** in macOS.
- **Reconnect to a server.** Open **Remote access → Connect to server**. Recently used or saved connections appear first. Search by name, address, username or protocol, for example `lin sftp`. Press Return for a single match or click **Connect** on the right row. Going back from Edit keeps the search. Removing a saved connection does not unmount a share or delete server files.
- **Add a connection.** The first time, the form opens directly. Select a protocol and enter the host, or paste an address such as `https://cloud.example.com:8443/team`. You can override the port and starting folder. Enter the username and password separately. For SFTP, FTP and WebDAV, **Test connection** leaves the draft unsaved. Choose **Connect and save** to keep it. Create a new connection to change protocols. macOS handles SMB mounts.
- **Troubleshoot and send feedback.** In Privacy and diagnostics, enable performance diagnostics for entry, task and window counts. At the next launch after a recorded crash, review the local report and choose **Got it** to dismiss that reminder. Use **About → Report an issue** to open GitHub. Review any details for private information before posting.

### Smart Organize (source build)

Select files in a local folder and press `⌘⇧R` or choose **File → Smart Organize**. The scope includes selected items eligible for renaming. With no selection, it includes all eligible items in the filtered list when the dialog opens, even those off screen. Check the count at the top right.

1. **Separate photos from documents.** **By type** groups files by destination. Existing folders can be reused. Files with occupied destinations, folders, links, dotfiles and unknown types stay in place. Expand a file to check the full path and choose another group. Use the pencil to rename a proposed folder, for example from `Images` to `Trip photos`.
2. **Number photos.** Sort the file list first. In **Batch rename**, enter `Trip_`, choose `001` and click **Preview changes**. Uncheck the second photo and the first and third still become `Trip_001.jpg` and `Trip_003.jpg`. Extensions are preserved. Use the pencil to edit an individual name. If a name is taken, change it or the prefix instead of overwriting a file.
3. **Ask for a rule (optional).** In **Describe with AI**, try “Number these photos with the prefix Trip_ and three digits.” Check the provider, model and scope. With no selection, you must opt in to sending information about all filtered items. **Send and preview** sends the request, names, types and full paths, not file contents. If the model returns a numbering rule, choose **Reuse numbering** to edit it locally without another request.

The first two modes run locally. Work in batches of up to 5,000 items and 500 steps, including folder creation. **Previewing does not change files.** Uncheck groups or individual changes before confirming. Dependent steps follow your choices. After **Confirm and run**, check History for results and undo options. Public build 4 lacks the local modes and the extra consent check. Select specific files before using a model in that build.

## Select folders or open them in a new window

| Goal | Action |
| --- | --- |
| Select several folders individually | Use their checkboxes. `⌘`-click toggles a file’s selection but opens a folder in a tab. |
| Select a range | Click the first item and `Shift`-click the last. You can also drag from empty space to select a rectangle. |
| Open a folder without losing your place | `⌘`-click for a new tab or `⌘`-double-click for a separate window. A single click waits for the system double-click interval. A double-click does not create an extra tab. |
| Copy a path | Open the information panel from the toolbar. The copy button next to the path copies the complete value even if the display is truncated. |
| Search the current folder | Use `⌘F` to filter by name. To jump to a file without filtering, focus the file area and type the name, pinyin, or initials. |

The same `⌘`-click gestures work on sidebar folders, Home drives, and recent folders. Right-clicking empty space keeps your selection but offers folder actions such as New, Paste, and Refresh. For file actions, right-click a selected file.

## Group tabs by project

1. Click the top **+** for a tab or double-click for a window. `⌘N` follows your multi-window preference under **Settings → Features**.
2. Right-click a tab to create or join a group. Use the header to rename, recolor, collapse, or add a tab to the group. Press `Enter` to save a name or `Escape` to cancel.
3. Drag a tab between groups or drag the header to move the whole group. Ungrouping keeps every tab. Detaching, merging, and reopening a closed tab preserve group membership.
4. Cycle through tabs in the file area with `Ctrl+Tab` or `Ctrl+Shift+Tab`. The target group expands automatically. These shortcuts do not interrupt typing in search, path, or settings fields.

To save space, turn on vertical tabs in **Appearance → Tab layout**, then collapse the left tab bar to icons. Layout preferences persist across restarts. Open tabs and groups last only for the current session.

## Sort by date and check transfers

- **Choose columns.** List offers nine fields. Drag headers to reorder them, drag edges to resize, and click a header to change the sort direction. Date sorting mixes folders and files. Last opened uses Aether’s own records and shows `—` when no record exists. Unknown sizes sort last.
- **Inspect thumbnails.** List, Grid, and Miller columns remember zoom independently. Wheel zoom is on by default. Turn it off or reset a view’s zoom in Appearance. List density has four levels: Relaxed, Normal, Compact, and Dense.
- **Choose a destination.** Copy to and Move to offer recent destinations, favorites, and open folders. Once you select a folder, you can leave the path field blank. Cross-window drops can default to Copy, Move, or Ask. Hold `Option` to copy or `Shift` to move. Cross-volume moves still keep the originals.
- **Check the result.** Even quick tasks appear in Recently finished. When the total size is unknown, follow the completed items and transferred bytes. Failure reasons appear at the end of a notice. Hover over its close button to pause dismissal. If Paste is unavailable, check that you copied files rather than plain text.

**If a restore fails**, check History. If another file occupies the original path, inspect it and save it elsewhere before retrying. Keep the history entries you may still need for undo. Back up important files first and check the [public preview limitations](STATUS.md).

## Find settings and change colors or languages

Press `⌘,` to open Settings. Search in English or Chinese for terms such as “font” or “wallpaper”. Select a result with the arrow keys and press `Enter` to reveal the control. Press `Escape` to clear the search. Expand sidebar categories to browse groups. Returning in the same window preserves the category, expanded items, and scroll position.

- **Colors.** Adjust the accent, font weight, 15 interface colors, and background opacity. Save different palettes for light and dark modes. Install Chinese Elegance 2.0 and choose a palette in **Appearance → More palettes**. 茶白 · 绿灰 · 青磁 uses black text; the other nine use white. Legacy Chinese Colors data is retained but hidden and inactive.
- **Wallpaper.** Set blur to zero to see the original image. Turning wallpaper off keeps the image and settings. Removing wallpaper clears the image. Native glass works independently of the wallpaper switch. Wallpaper refraction requires it to be on.
- **Languages.** Install and enable a language pack in **Plugins → Official**, then select it in **Appearance → Text & language**. App upgrades keep your installed translations. When versions differ, choose **Install bundled version** to replace them.
- **System menus.** After installing and enabling the system context menu plugin, select **System menu** in **Appearance → Context menu**. Disabling the plugin restores the default MD menu.
- **Toolbar.** Drag the handles in **Features → Toolbar** to reorder entries. Hidden entries move to the always-visible **More file operations** menu. To customize a shortcut, click its key combination and record a new one. Restore one binding or all defaults.

## Connect to shared folders and external drives

In **Remote access**, enter `smb://server` to have macOS list the available shares, or `smb://server/share` for a known share. After mounting, file operations use your account’s permissions. Saved SMB connections retain the address and username. macOS manages passwords. Click a saved connection to mount it again.

**External disks** lists mounted volumes that macOS identifies as external. It excludes network mounts, disk images, and recovery volumes. Use **Storage** to see capacity across all volumes. Wait for transfers to finish before ejecting. See [validation status](STATUS.md) for outstanding NAS and external drive checks.

## Configure terminal startup scripts

1. Choose a terminal in **Files**, or add a custom installation such as Otty.
2. In **Features → Terminal startup scripts**, add a command or choose a file. Check each row’s source and contents before selecting it and turning on **Enable custom terminal commands**. Imported scripts require review.
3. Open a terminal from the file menu. The checked, nonempty rows run in order in one terminal, leaving an interactive prompt. Executable files run directly. Non-executable text scripts use the interpreter specified in their shebang, or zsh if absent. Aether does not change file permissions.

**Older commands still run.** The switch controls Custom terminal command, Terminal arguments, and the checked startup scripts, in that order. Terminal arguments also runs as a command. When moving to row-based scripts, check the two older fields to avoid running commands twice.

## Restore just what you need

| Goal | Where to go and what changes |
| --- | --- |
| Undo one AI settings change | Open **History → Settings history** or **AI providers → Settings history and undo**. In the source build, you can also choose **Smart Organize → App settings → Settings history**. You can export the previous configuration first. A later edit to the same field causes a conflict. Other preferences are preserved. |
| Restore the default workspace | Choose **Plugins → Workbench profiles → Restore built-in workbench**. This does not reset all preferences. |
| Reset preferences | At the bottom of **System → Privacy & diagnostics**, choose **Restore initial settings…** and review the scope. The reset covers appearance, shortcuts, terminals, declarative plugins, and AI configuration. Files, favorites, tags, history, remote connections, saved workbench profiles, and code plugins are kept. |

AI settings records and internal snapshots stay in the current profile. The interface shows the latest 100 records. File history retention does not affect them. Before changing machines or reverting a version, see [backups and test profiles](../README.en.md#data-backups-and-test-profiles).
