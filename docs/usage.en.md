# Aether user guide

[Download and install](../README.en.md#quick-start) · [Keyboard shortcuts](../README.en.md#keyboard-shortcuts-macos) · [简体中文](usage.md)

The steps below use the default macOS shortcuts. If you changed them, check **Settings → Operation guide → Current shortcuts** for your bindings. Some Windows x64 features are incomplete or have compatibility issues. See the [Windows guide](windows.md).

## First steps

**Install or upgrade**

- **First launch.** `1.0.1-beta` starts with all plugins disabled in a new profile. Default icons, Chinese and English are built in. Choose a package under **Settings → Plugins → Official**, review its permissions and confirm installation to enable it. Checking a row alone neither installs nor enables a plugin.
- **Upgrade.** Quit Aether, keep the previous app and [back up the entire data folder](../README.en.md#moving-settings-or-backing-up-the-whole-profile). On macOS, use **Settings → About → Check for updates**. On Windows, [download the portable ZIP](../README.en.md#quick-start), quit Aether and extract the entire archive into a new folder. Keeping the same data folder preserves installed plugins and their enabled or disabled state.
- **Roll back.** Aether migrates older databases on first launch. Use the previous app with your complete pre-upgrade backup in a separate data folder. Do not open the migrated database with the old app.

### Explore the file window

- **Identify hidden items.** Press `⌘⇧.` to show or hide them. Dot-prefixed items such as `.gitignore` appear dimmed until selected. Regular files inside a hidden folder keep their normal contrast.
- **Continue working.** Home puts pinned, frequent or favorite folders and recents above tags and drives. With no recommendations, start from Desktop, Downloads or Documents. Address suggestions show the parent when folders share a name.
- **Select first.** Select transferable local items to see **Copy to…**, **Move to…** and **Add to tray…** at the bottom. With only folders selected, `⌘⇧R` offers these actions too. Local sorting and numbering leave folders in a mixed selection untouched.
- **Collect across folders.** Choose **Add to tray…** and check the names, source folders and sizes. Leave the first name blank to create **My tray**. Later you can choose an existing tray or create another. Click **Done** after saving, then collect from other folders. At the destination, open **File trays** without a selection or click **Manage trays**. Click a name to inspect the tray and check the trays to transfer. Review the path and count, then choose **Copy here** or **Move here**. Clearing or deleting a tray keeps the originals.
- **Find the other tools.** Share, Terminal and Refresh appear by default. Plugin workbench, Tags, Show hidden files and New tab / window are under **More file operations**. The + button stays in the tab bar. Existing layouts are preserved. Choose **Settings → Features → Toolbar → Reset toolbar** for the new layout or **Show all tools** to see everything.
- **Run a plugin on files (development branch).** With a file command enabled, select regular local files, right-click and choose a command under **Plugin commands**. Opening the menu does not run a plugin. Reopen it if the selection, profile or plugin settings change.
- **Cancel address editing.** Press `Esc` or click the blank area to the right of + in the tab bar to restore the current path without navigating.
- **Read long filenames.** Open **Tasks** and drag the lower-left corner left or down. The size is remembered for this window. Hover over a title for its full name. When previewing one item with `⌘I`, scroll past the details to find **Open** and **Add to tray…** just above **Copy to…**.
- **Find a setting.** Press `⌘,` to browse all categories or search for “wallpaper” or “shortcuts”. **Frequent** starts hidden. When you reopen Settings, it shows up to four categories visited at least twice in the last 32 visits, ranked by frequency and then recency.
- **Draft an app action.** Type “Switch to dark mode” under **Smart Actions → App actions** before setting up a model. Select a model before sending. New Ollama connections include a name and `http://localhost:11434`. The API key is optional. Refresh to select the only available model automatically or choose from several.
- **Connect to a server.** Paste a full address to fill in the protocol, port and starting folder. Expand **Port, path and name** to override them.

### Save a workspace (development branch)

1. Choose a layout from the arrow next to the pane icon. Drag a divider, double-click to equalize that row or column, or press `Esc` during a drag to revert. Press `⌘4` to focus one pane and again to restore the split.
2. Choose **New tab in this pane** or use the pane’s + button. Drag a spare tab to another pane without moving files. Each pane keeps 1–16 tabs.
3. Choose **Save or open worksets**. Save up to 16 named arrangements, including proportions, local folders, views, active tabs and the active pane. Searches, selections and history stay out. Focus mode saves the whole split; explicitly choose Single pane to save only one pane.
4. Open the layout menu and choose a workset under **Recently saved**, or press its number (`1`–`3`). If it’s open in this window, you return to its tab with your temporary layout and selection intact. Otherwise it opens in a new tab. Your skin stays the same.
5. To open a separate copy, use **Save or open worksets**. Only workset skins reopen the latest save automatically, and an explicit path takes precedence.

### Everyday tasks

- **Return to a folder.** Click the pencil to edit the address, or double-click it (or press `⌘L`) to select the whole path. Press Backspace once to browse suggestions, or type a name, pinyin initials (e.g. `sjg` for 设计稿), an absolute path or `~/`. Click a folder or use `↑` / `↓` and Return. A complete path opens as typed unless you explicitly select a suggestion. Press `Esc` to cancel.
- **Complete a path.** Type a prefix or keyword and press `Tab` to fill in the first or selected folder. Keep typing or press `Tab` again for the next level. Press Return to navigate.
- **Tune suggestions.** If you often open Designs from Projects, Designs moves up when editing the address in Projects. Click `…` or right-click a result to pin, unpin or stop suggesting it. To restore a hidden suggestion, type its full path, then choose **… → Suggest again**.
- **Clear learned history.** Visits lose half their weight each week. Removing or clearing recents forgets the corresponding visit counts and folder pairs. Pins, ignored folders and favorites stay as you set them. Subfolders can still appear. Suggestions run locally; keywords are neither saved nor sent to a model.
- **Save clipboard text.** Copy plain text, right-click empty space in a local folder and choose **Paste as Text File…**. Keep the timestamped name or enter your own. Aether writes up to 8 MiB of UTF-8 text with line breaks intact. A name conflict never overwrites a file. Retrying uses the original text. Regular Paste and editing shortcuts are unchanged.
- **Track or stop tasks.** Tasks combines progress by byte count. If any total is unknown, it shows bytes processed instead. **Stop all** cancels the current queue and lets running tasks finish cleanup. It does not undo completed work.
- **Pick up where you left off.** The next launch fits the saved window within the primary display. Back and Forward restore your scroll position in a folder. Create a folder from an empty directory or clear an empty search in one click.
- **Inspect a file.** Preview a single local item to see available pixel dimensions, media duration and Unix mode bits. Turn off folder size estimates in Files to stop background estimates without disabling on-demand calculations in Preview.
- **Preview files in sequence.** Press `⌘I` in the file area, then use the arrow keys to change files. The panel slides in only when you open it. To skip transitions for Preview, Tasks, notifications and dual-pane focus, turn on **Reduce motion** under **Accessibility → Display** in macOS.
- **Reconnect to a server.** Open **Remote access → Connect to server**. Recently used or saved connections appear first. Search by name, address, username or protocol, for example `lin sftp`. Press Return for a single match or click **Connect** on the right row. Going back from Edit keeps the search. Removing a saved connection does not unmount a share or delete server files.
- **Add a connection.** The first time, the form opens directly. Select a protocol and enter the host, or paste an address such as `https://cloud.example.com:8443/team`. You can override the port and starting folder. Enter the username and password separately. For SFTP, FTP and WebDAV, **Test connection** leaves the draft unsaved. Choose **Connect and save** to keep it. Create a new connection to change protocols. macOS handles SMB mounts.
- **Troubleshoot and send feedback.** In Privacy and diagnostics, enable performance diagnostics for entry, task and window counts. At the next launch after a recorded crash, review the local report and choose **Got it** to dismiss that reminder. Use **About → Report an issue** to open GitHub. Review any details for private information before posting.

### Navigate with mouse side buttons (development branch)

**Back** and **Forward** share the toolbar history. After visiting A → B → C, go back to B and open D. Forward now follows the new branch. At either end, another click does nothing.

In the original layout and 暮岚, the buttons follow the active pane, not the pointer. They pause while you edit a path, search or use a dialog. They do not close or reopen tabs.

### Discover Finder Classic, Soft color and plugin sets (development branch)

New profiles start with the original layout. Go to **Settings → Appearance → Skins → Discover skins & icons** or search settings for “Finder Classic”. Choose **Install & apply** for 访达 · 经典. Apply Soft color separately if you want its icons. Switch back to the original in Appearance. Use **Edit a copy** to change layout, dimensions and colors, undo changes, or export a separate skin.

**Settings → Plugins → Discover** also offers Photo delivery and Data inspection. Use **Install plugin…** to import a local `.aether-set`. Review each permission before confirming. Installing a collection keeps your current skin and icons.

### Two workbenches, one set of plugins (development branch)

With the CSV / JSON preview and checksum plugins enabled, you can put tables first in a **Data analysis** profile and checksums first in **File verification**.

1. **Create and switch.** In **Settings → Plugins → Workbench profiles**, enter “Data analysis”, choose **Save profile**, then **Apply** next to the new profile. Only the **Active** profile is editable.
2. **Customize the file menu.** Under **Command order**, use the arrows to move the CSV / JSON preview command to the top. Click the eye icon to hide the checksum command from the file menu. Changes save automatically. Right-clicking lists the first three applicable commands that aren’t hidden. **Plugin workbench** still lists all applicable commands, including hidden ones, and matching previews.
3. **Choose a CSV preview.** Select one local CSV file and press `⌘I`. Under **Profile preview**, choose **Set for profile** next to the table provider, then **Open data preview**. This affects only `.csv` in this profile. **Use global** follows the global default. **Built-in** always shows file info. If your chosen provider is unavailable, Aether shows file info but keeps your choice.
4. **Save a copy before editing.** Return to **Workbench profiles**, enter “File verification” and choose **Save profile**. The copy keeps the order, menu visibility and preview choices. It doesn’t become active until you choose **Apply**. Then show the checksum command, move it to the top and choose **Built-in** for CSV. Use **Apply** to switch back and forth.

Choose **Export…** to share a JSON file. **Import profile…** won’t apply the profile, install plugins or grant permissions. Changing only the order still exports v1. If you hide commands or set a profile preview (including **Built-in**), the recipient needs a version that supports v2.

### Batch rename with a plugin (development branch)

1. Install the [prefix example](plugins/rename.md) in **Settings → Plugins**, review its permissions and enable it. It receives file names and temporary IDs, not file contents. No model is needed.
2. Select 1–500 local files. Run the `sorted-` prefix command in the plugin workbench. Files with the prefix are skipped. Review the names, expand a row for the full path, or use the pencil to edit a name and refresh the preview.
3. Uncheck unwanted changes and confirm the count. Cancelling the review changes nothing. If another window changed the profile or revoked access, run the command again.

Existing files are never overwritten. If you stop the task or a name conflict arises, completed changes remain. You can undo them individually in History, even after disabling the plugin.

### Group by progress (development branch)

With the prefix example `0.1.1` enabled, choose **Sort and group → Group by progress**. The command checks the exact lowercase prefix: `sorted-invoice.txt` counts as done, but `Sorted-cover.jpg` and `trip.jpg` do not. Grouping alone never renames files.

List, Grid and Columns share this choice within the active pane. You can sort within groups or compare the same folder in another pane. Removing the grouping or disabling the plugin keeps the sort and selection. After re-enabling the plugin, choose the grouping again.

### Browse a ZIP without extracting (development branch)

1. Install **ZIP directory preview** `0.1.2` from the official plugins or import `archive-preview.aether-plugin`. Allow access to the selected file. ZIP compression is not required.
2. Select one local ZIP and run its directory preview in the plugin workbench. Browse from the root, or use `⌘F` to filter the table. Double-click a match, or press `Enter` to reveal the selected row or the first match.
3. The new tab is read-only. Switch between List, Grid and Columns. Sort by size or compressed size in List. Press `⌘I` for the internal path, original row number and sizes. Use the breadcrumb or `⌘↑` to go up.
4. Return to the original table to locate the entry by row number. If the filter hides the entry, Aether clears the filter and keeps the sort. Drag column dividers to resize, or double-click to reset.

This snapshot does not extract, open or change the files inside. Run the preview again if the ZIP changes. Ambiguous paths such as `../outside.txt` remain visible in the original table. The [example](../examples/plugin-archive-preview/README.md) accepts archives up to 32 MiB and 10,000 entries.

## Smart Actions

Press `⌘⇧R` in the file area or choose **Smart Actions** from the toolbar or the macOS **File** menu. In the same dialog, you can organize a selection, find files to organize, or change the app. **Local actions need no model. A preview leaves the original files untouched.**

### Folder tools: compare, deduplicate and save searches (development branch)

Press ⌘⇧R and choose **Folder tools**. Click a result for the full path or use its folder icon to locate it in a new tab. These tools run locally.

- **Deliver new photos only.** Open Originals and Delivery in separate panes. Check the direction, then choose **Compare → Select new only → Review**. Confirm after checking the list. Destination-only files stay put. Files with matching names are compared byte for byte. Replacements require individual selection and **cannot be undone**. Do not nest the roots. New folders with hidden contents are skipped if hidden files are off.
- **Keep the right original.** Choose a scope under **Duplicates**. Empty files are ignored and hard links count once. Matching samples still require a full byte comparison. The lower file is kept. **Keep upper file** changes the keeper across the group and clears that checkbox. Only selected copies go to Trash after review and confirmation.
- **Repeat a search.** In **Global search**, choose a folder, all open panes or Home. Try “images > 1 MB”. Save up to 16 smart folders. Each stores the query, scope and hidden-file preference. Load one and search again to get fresh results.

Scans stop at 250,000 entries, 5,000 results or 64 levels. Narrow the scope if needed. Scans skip symbolic links and nested mount points. Cancel at any time. Rescan if files change after review.

### Smart Organize: check destinations before changing files

Sort the list in a local folder and select files first. Opening the dialog fixes the scope and order. Only selected items eligible for renaming are included. With nothing selected, the scope includes all eligible items in the filtered list, even those off screen. Check the scope and count.

- **Separate photos from documents.** **By type** opens first. For a folder with two JPGs, two TXT files and one file of an unknown type, **After** shows two files each in `Images` and `Text documents`. The unknown file stays put. Switch to **Before** to compare. Aether can reuse an existing folder. It skips occupied destinations, folders, links and dotfiles.
- **Adjust destinations.** Open a folder to see its group or choose **Destinations** to see all groups. Use the pencil to rename the proposed `Images` folder to `Trip photos`. Expand a file to check the full path or choose another group next to **Move instead to**. Uncheck a whole group or an individual file. Unchecking the last file also drops the step to create its folder. The button shows the updated count, for example **Move files (4)**. Check it before proceeding.
- **Number photos.** In **Batch rename**, enter `Trip_`, select `001` and click **Preview changes**. Choose **Edit items** and uncheck the second photo. The first and third still become `Trip_001.jpg` and `Trip_003.jpg`. Numbering preserves extensions and skips folders and links. Use the pencil to edit one name. If a name is taken, change it or the prefix and preview again.

A batch can include **5,000 candidates**, but a plan can have only **500 steps**. Moving 499 files and creating one folder takes all 500 steps. If you reach the limit, narrow the scope and work in smaller batches. Check **History** for results. Only operations with the required records can be undone.

### Local rules: reuse an organizing task (development branch)

1. Select photos, press `⌘⇧R` and choose **Smart Organize → Local rules**. With no selection, the scope is the current filtered list. Only regular files directly in this folder are eligible. Folders, links and dotfiles stay put.
2. Edit an example or enter one English or Chinese rule. Try `Move images name contains "Sea" to "Retouch"`, `Organize images from last month by month` or `Rename *.jpg to Trip_001`. Filter by type, extension, size, date modified or name. Choose one action: group by type or month modified, move to a subfolder or number files. No model or network connection is needed.
3. Check the match count, then **Preview changes**. Conflicts and unchecked items can reduce the final count. Edit individual names, exclude items or cancel. Changing the rule clears the preview. Review before confirming; the 500-step limit still applies.

**Save rule** keeps up to 16 rules. You can also save numbering from **Batch rename** or a reusable numbering suggestion from a model. **Saved** fills in only the conditions and action. Previous files, one-off edits and approvals are never reused. Preview again in the new folder. Rules never run automatically.

### Smart Find: organize large videos from last month

1. Choose **Smart Find** and enter “Videos modified last month over 100 MB.” This searches regular files eligible for renaming in the current local list, not just your selection. It doesn’t search subfolders or read file contents. You can also enter part of a file name, such as `Cover.jpg`.
2. Check the type, modification date and size chips. Click `×` to remove a condition or `+` to add the one shown. The query updates to match. “Last month” means the previous calendar month. You can also use “today” or “this month.” Size comparisons such as `> 100 MB` and `< 1 GB` exclude the exact threshold.
3. Page through the results. **Organize matches** replaces the original scope in **Smart Organize** with **all matching files**, not just the current page. If there are no matches or more than 5,000, adjust the query. You still need to confirm before applying changes. If you return to Smart Find and the matches change, choose **Organize matches** again. The old list can no longer be applied.

### App actions: set the layout, show hidden files or manage plugins

- No file selection is needed. Under **Local shortcuts**, choose **List left, grid right** or toggle hidden file visibility. Review the preview and click **Apply changes**, or **Cancel** to leave things as they are.
- Confirming **Install and manage plugins** only opens the plugin manager. Choose the plugin there and review permissions before deciding whether to install or enable it.

### Optional: when does a model receive data?

Select a model in **Settings → AI providers** and save. **Send and preview** sends the request immediately. Cancelling the preview only stops local changes. File and app instructions stay separate. Editing the request or switching sections invalidates the plan.

- **Smart Organize → Describe with AI:** Try “Number these photos with the prefix Trip_ and three digits.” Check the provider, model and scope. With no selection or after transferring search results, you must opt in to sending details of all items in scope. The request includes your instructions, names, types, full paths and destination folder paths, not file contents. If the model returns a numbering rule, choose **Reuse numbering** to edit it locally without another request. If selected steps move items to Trash, confirm the count separately. Changing the selection clears that confirmation. Some operations cannot be undone automatically.
  - **Check destinations (development branch).** Expand **Move to another folder** to see the full source and destination paths. Trash rows flag undo limits in red. The model cannot authorize overwriting an existing file.
- **App actions → Customize appearance with AI:** Try “Use dark mode, size 16, and bolder text.” The request includes your instruction and the current theme mode, font size, font weight and wallpaper URL, not a file list. Compare the old and new values before confirming. A preview may download the wallpaper. After confirming, open **Settings history** to [export a backup or undo the change](#restore-just-what-you-need).

## Expand folders in List

In a regular folder, press `⌘1` on your Mac’s internal drive or `Ctrl+1` on a local fixed drive in Windows. Click the arrow next to **Contracts** to see its contents, then click again to collapse it. **The arrow alone leaves your selection unchanged.**

- **Browse.** Click an indented row to focus it and clear this pane’s selection. Double-click or press Enter to open it. Press `→` to expand or visit the first child, and `←` to collapse or return to the parent without selecting it.
- **Work on files inside.** Double-click **Contracts** and check the address bar before selecting files. Shift, rectangle selection and Select All only include direct items in the current folder.
- **Work on the whole folder.** Checking **Contracts** counts as one item, but copying, moving or deleting it includes everything inside, even when collapsed.

Arrows are unavailable in filtered or grouped lists, collections, Trash or Recycle Bin, remote locations and directory links. On macOS, cloud folders, external drives and app packages are also excluded. On Windows, Aether skips network shares, mapped drives, non-fixed drives, reparse points such as directory junctions, and cloud placeholders. Double-click a folder without an arrow to enter it.

## Select folders or open them in a new window

| Goal | Action |
| --- | --- |
| Check individual files or folders | When checkboxes are visible, only clicking the box checks an item. Clicking a name, icon or row background moves focus without replacing existing checks. With no checks, you can preview or act on the item you clicked. |
| Select a range | Click the first checkbox and `Shift`-click the last checkbox. You can also drag from empty space to select a rectangle. |
| Open a folder without losing your place | `⌘`-click for a new tab or `⌘`-double-click for a separate window. A single click waits for the system double-click interval. A double-click does not create an extra tab. |
| Copy a path | Open the information panel from the toolbar. The copy button next to the path copies the complete value even if the display is truncated. |
| Search the current folder | Use `⌘F` to filter by name. To jump to a file without filtering, focus the file area and type the name, pinyin, or initials. |

The same `⌘`-click gestures work on sidebar folders, Home drives, and recent folders. Right-clicking empty space keeps your selection but offers folder actions such as New, Paste, and Refresh. Right-click a checked item to act on the batch. Right-clicking an unchecked item clears the previous checks and targets just that item.

## Group tabs by project

1. Click the top **+** for a tab or double-click for a window. `⌘N` follows your multi-window preference under **Settings → Features**.
2. Right-click a tab to create or join a group. Use the header to rename, recolor, collapse, or add a tab to the group. Press `Enter` to save a name or `Escape` to cancel.
3. Drag a tab between groups or drag the header to move the whole group. Ungrouping keeps every tab. Detaching, merging, and reopening a closed tab preserve group membership.
4. Cycle through tabs in the file area with `Ctrl+Tab` or `Ctrl+Shift+Tab`. The target group expands automatically. These shortcuts do not interrupt typing in search, path, or settings fields.

To save space, turn on vertical tabs in **Appearance → Tab layout**, then collapse the left tab bar to icons. Layout preferences persist across restarts. Open tabs and groups last only for the current session.

## Number rows, filter history and preview code (development branch)

- **Number rows.** In Settings, enable **No.** in List columns. Numbers start at 1 and follow sorting and filtering. Group headings and expanded children are not counted. Reorder or resize the column without changing the sort. The four default columns stay the same.
- **Find a day’s work.** In History, choose **Custom dates**. Enter `2026-12-31` in both fields to include that whole local day. You can leave one end blank. Invalid dates keep the previous results visible and disable deletion.
- **Count folder items.** On Home, choose **Count items** under a shortcut. The count covers one level and respects hidden-file settings. A scan over 10,000 entries shows a limit message. Retry if the folder was unavailable.
- **Read code.** Select a local Rust, Python, JavaScript or JSON file and press `⌘I`. Syntax colors apply to the first 8 KiB at most. In the default layout, a narrow window temporarily hides the sidebar to fit Preview.
- **Switch to German.** Install the official German plugin and select **Deutsch** under **Appearance → Text & language**. When following the system language, Aether checks the preferred language when the window becomes active again.
- **Connect with a key.** For SFTP choose **Private key**, enter an absolute path and optionally a passphrase. Password and SSH Agent are also available. When editing, a blank field keeps existing credentials. Before changing identity or key, forget the old credentials or supply new ones. Confirm **Forget saved credentials…** to remove only those credentials without connecting or saving other edits.

## Sort by date and check transfers

- **Choose columns.** Community build 5 offers nine fields. The development branch adds an optional row number. Drag headers to reorder them, drag edges to resize, and click a sortable header to change direction. Date sorting mixes folders and files. Last opened uses Aether’s own records and shows `—` when no record exists. Unknown sizes sort last.
- **Read the full timestamp.** When Preview narrows the list, Modified and Created show the date first. Drag the bottom scrollbar to bring the column into view. If the column itself is too narrow, drag its header edge to widen it.
- **Adjust the size.** Point at the file area, hold `⌘` and scroll to zoom in 10% steps. List, Grid, and Miller columns remember zoom independently. Turn off wheel zoom or reset a view’s zoom in Appearance. List density has four levels: Relaxed, Normal, Compact, and Dense.
- **Choose a destination.** Copy to and Move to offer recent destinations, favorites, and open folders. Once you select a folder, you can leave the path field blank. Cross-window drops can default to Copy, Move, or Ask. Hold `Option` to copy or `Shift` to move. Cross-volume moves still keep the originals.
- **Check the transfer.** Review the source, destination and top-level counts. For “3 selected · 2 new · 1 existing,” choosing Skip on a move leaves one item in place. Source duplicates are incoming items competing for the same path. Keep both renames incoming items. **Replace overwrites existing contents and cannot be undone.**
- **Confirm or cancel.** Copy to and Move to require confirmation after you choose a policy. Cancelling keeps any folders you explicitly created. For ordinary pastes and drops, choosing a conflict policy starts the operation immediately. If Paste is unavailable, check that you copied files rather than plain text.
- **Check the result.** Notices and History count actual outcomes. Replacements are included in the completed count. Even quick tasks appear in Recently finished. When the total size is unknown, follow the completed items and transferred bytes. Failure reasons appear at the end of a notice. Hover over its close button to pause dismissal.
- **Delete and undo.** Move to Trash runs immediately. Check History for undo availability. Permanent deletion is off by default. When enabled, review the selection count, total including folder contents, and size. Press `Esc` to cancel. Confirming bypasses Trash and cannot be undone.

**If a restore fails**, check **History**. On macOS, build 5 verifies items and stages them on the same volume before moving them to Trash. If no safe location is available, it stops instead of deleting anything permanently. If a move to Trash fails and the original path is occupied, check History for a recovery location and inspect the file before moving it. If Undo hits a name conflict, save the conflicting file elsewhere before retrying. Keep the history entries you may still need for undo.

## Jump to settings from Files (development branch)

1. Press `⌘F` or `⌘K` in Files (`Ctrl+F` / `Ctrl+K` on Windows) and type `s::wallpaper`. For a specific control, try `s::wallpaper blur`. You can also use `s：：wallpaper` or `set:wallpaper`.
2. Choose with `↑` `↓` and press `Enter`, or click a result. Aether opens the section, scrolls to the control and highlights it for about three seconds without changing its value. Press `Esc` to cancel and keep your folder filter.
3. Looking for instructions? Try `s::restore deleted`. Results with a book icon open the matching entry in the operation guide. In Settings, search for “restore deleted” without a prefix.

Without a prefix, `⌘F` filters the current folder and `⌘K` searches favorites, recent locations and open tabs. In a plugin table, `⌘F` still filters the table. Use `⌘L` to enter a full path.

On Windows, use `Ctrl+F`, `Ctrl+K` and `Ctrl+L`. Use `Ctrl+scroll` to zoom, hold `Ctrl` while dropping to copy or `Shift` to move. Space opens files in their default apps rather than macOS Quick Look. Restore recycled files through the system menu in **Locations → Recycle Bin**; Aether cannot undo Windows recycling. See [Windows notes](windows.md) for platform limits and build coverage.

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

Each terminal keeps its own startup settings. For example, on a Mac you can run a project script in Otty while leaving a clean prompt in Terminal.

1. In **Settings → Files → Terminal**, select Otty. Check that the heading says **When opening Otty**, then enter a command or add a script. Select Terminal and turn off its startup commands. Otty keeps its own settings.
2. In a file window, **right-click or hold** the toolbar’s terminal icon. Hover to see names. A dot marks the current app. Choose a different icon or use **+** to add an app. The choice persists across restarts. Switching neither launches the app nor runs commands. If an icon is unavailable, a generic terminal icon appears without changing the selected app.
3. **Click** the icon or use the file menu to open the selected folder, a selected file’s parent, or the current folder if nothing is selected. Each app’s switch controls the custom command, terminal arguments and checked nonblank script rows, in that order. Arguments also run as a command, so avoid repeating them in a script.

**macOS:** Review each script’s source and contents before enabling it. Executable files run directly. Non-executable text scripts use the interpreter in their shebang, or zsh if absent. Aether does not change permissions. Other custom apps that lack startup support can only open folders.

**Windows:** Windows PowerShell is the default. Only `powershell.exe` and `pwsh.exe` support startup commands and scripts. Use PowerShell syntax. Other custom apps can only open folders. If you see a startup command error, turn off commands for that app or switch to PowerShell.

**Upgrades and imports:** When reusing your data directory, only the previously selected terminal inherits the old settings. Backup imports disable startup commands for each terminal and require review of each script. Confirming removal clears that app’s settings, not the script files.

## Restore just what you need

| Goal | Where to go and what changes |
| --- | --- |
| Undo one AI settings change | Open **History → Settings history** or **AI providers → Settings history and undo**. You can also choose **Smart Actions → App actions → Settings history**. You can export the previous configuration first. A later edit to the same field causes a conflict. Other preferences are preserved. |
| Restore the default workspace | Choose **Plugins → Workbench profiles → Restore built-in workbench**. This does not reset all preferences. |
| Reset preferences | At the bottom of **System → Privacy & diagnostics**, choose **Restore initial settings…** and review the scope. The reset covers appearance, shortcuts, terminals, declarative plugins, and AI configuration. Files, favorites, tags, history, remote connections, saved workbench profiles, and code plugins are kept. |

AI settings records and internal snapshots stay in the current profile. The interface shows the latest 100 records. File history retention does not affect them. Before changing machines or reverting a version, see [backups and test profiles](../README.en.md#data-backups-and-test-profiles).
