# UI feature and settings consumer audit — 2026-11-27

> Historical snapshot. The 60 settings fields and counts below describe the November 27 audit. The linked CSV was updated on December 1 and retains that later sample. For the December 25 comparison and its evidence limits, see [feature coverage](feature-coverage.md).

The source snapshot has **170/170 feature rows and 60/60 settings fields** mapped. Runtime acceptance remains with `ui_acceptance` and root. The attached [feature coverage CSV](feature-coverage.csv) retains the baseline status in a separate column; source-complete rows do not claim a passed pointer/key or native-system test.

This audit read the feature and field inventories, the GPUI app/views/state modules, relevant core services and tests, macOS adapters, packaging scripts, and existing evidence notes. It did not build or run the application, click native controls, or execute new tests. Existing `core-implementation.md`, `integration-fixes.md`, and `expressive-list.png` are cited only for the behavior they actually establish. All in-scope rows have `unverified_runtime` until the interaction owner supplies the relevant run evidence. Files being repaired concurrently can supersede this source snapshot.

`implemented` means a reachable consumer and implementation were found for the stated behavior. `partial` identifies a missing part or an unresolved acceptance condition. `missing` means no UI implementation was found. `planned` and `excluded` retain their frozen scope; planned migration infrastructure already present is described without promoting it to a new product feature.

Current source classifications: **excluded: 8**, **implemented: 81**, **missing: 5**, **partial: 56**, **planned: 20**.

## Findings that change acceptance

These findings were sent to the UI owner and, for their files, root. They should be resolved in code and then reflected in the CSV; changing a label alone does not complete a feature.

| Affected features | Source finding | Next responsible owner |
|---|---|---|
| F043, F053 | Marquee uses only currently rendered row bounds; no content-space virtual hit model. Repeated typeahead always picks first match. Grid arrows step one item; scrolling uses entry index rather than virtual row index. | UI interaction owner |
| F032, F036, F166 | Checkbox/index controls absent. Media width/height/linking only save settings. Folder size toggle has no caller of core directory size. | UI interaction owner |
| F008, F027, F116 | Window bounds always center at fixed size. Navigation history recreates Pane without scroll anchor. No tab detach-to-new-window path; CmdW removes the window without the native close guard. | UI interaction owner |
| F117 | Drop intent takes Alt/Cmd only, Cmd is fixed Move, Shift is missing; frozen contract calls for Cmd flip/Option Copy/Shift Move. | UI interaction owner |
| F135, F136 | Remote UI creates a new connection and tests it; no edit/delete management or private-key/passphrase/Clear secret controls. Only four saved connections appear in sidebar. | UI owner; core/platform API already exists |
| F150, F151 | Clipboard read-text API and native file picker exist but no browser action consumes them for TXT paste or file import. | UI interaction owner |
| F074, F075, F070, F071 | Directory exact size/cancel, local color-tag management/filter, image dimensions, and video duration are missing from user paths. | UI owner with existing core/platform services |
| F091, F092, F144 | Tasks have individual progress/cancel; no total aggregation or independent Cancel All. History lacks filename query and local date-boundary selection. | UI interaction owner |
| F101, F102, F126, F127 | Permission check exists only in diagnostics. No startup/failed-access guidance or focus-return retry. No panic-file hook/startup crash notice, config-folder or recent-crash action. | Root/platform integration |
| F011, F020, F107, F121 | Appearance observer is created only after path Enter; no locale-change subscription or settings broadcast to peer windows. Reduce Motion value is read into assets but not consumed by Material motion. | Root and UI lifecycle owner |
| F013–F015, F017–F019 | Legacy preset catalogs incomplete. Six theme tokens have no reader. Root plain-text font remains hardcoded; some strings bypass i18n. Some image paths remain UTF-8-only. | Root theme/i18n/settings owner |
| F100, F104, F108, F164, F165, F170 | Missing set-current-as-home, terminal picker, full settings reset, diagnostics toggle consumer, selected-path explicit tab/window entry, and feedback link. | Root settings plus UI owner |
| F088 | Volumes refresh manually; no mount/unmount event consumer was found. | Platform/UI owner |
| F141, F143 | AI execution bypasses shared TransferManager and recorded-operation journal. Its provider lookup silently falls back to first enabled endpoint when active selection is empty/unavailable. | Root/security owner; UI `network.rs` integration |
| F125, F118 | Actual VoiceOver and overlapping-window drag foreground behavior remain unverified. | Native integration acceptance owner |

The F064 freeze is respected: the current “制作副本 / Duplicate” action uses Copy to the original parent with KeepBoth. No Finder alias capability was introduced. Native context-menu mode has a real NSMenu path (`file_actions::native_context_menu` → `menu::popup_for_view`) shared with Material action availability. Open With/default associations, default startup location, Quick Look, wallpaper loading, and command-preview-before-terminal-execution each have actual consumers.

## All 60 settings fields and their consumers

All keys are currently retained as flat `Settings.values` keys. The inventory's dotted `target` is a logical destination, not a current JSON path. Registry/validator presence alone is not counted as a runtime consumer. `consumed` below is a source observation, not a runtime pass. Import-only and intentionally ignored credentials remain separate from visible settings.

| Field | Audit state | Actual consumer | Gap or boundary |
|---|---|---|---|
| `mode` | partial | `app::apply_theme / appearance::update_window_effects` | Light/dark/auto applies; OS appearance observation is incorrectly installed only after path Enter; cross-window propagation absent |
| `accentColor` | consumed | `app::set_setting → theme::apply` | Strict HEX; schemes and swatches consume it; full legacy preset catalogs incomplete |
| `blurIntensity` | unconsumed | `core Settings range; app::set_setting invalidates native_revision` | No renderer uses numeric blur intensity |
| `transparency` | partial | `appearance::workspace_background` | Only applies while native surface is applied; alpha is capped at 0.88; no cross-window test |
| `enableMica` | contract_drift | `appearance::update_window_effects → WindowMaterial::Blur` | Frozen target says legacy import-only/not-applied; current setting enables native blur |
| `enableLiquidGlass` | partial | `appearance::update_window_effects → WindowEffects::apply` | Capability/applied/reason consumed; preference saved before successful apply, unlike frozen field contract |
| `fontFamily` | partial | `theme::apply and Material typography hook` | Root view still explicitly applies .AppleSystemUIFont; ordinary text font must be checked |
| `gridSize` | import_only | `Settings::from_legacy` | Seeds gridWidth/Height only when absent; no second runtime geometry consumer |
| `gridWidth` | consumed | `files::render_grid / grid_card` | Column count and card width; media linking behavior missing |
| `gridHeight` | consumed | `files::render_grid / grid_card` | Virtual row and card height |
| `gridGap` | consumed | `files::render_grid` | Virtual row pitch and horizontal gap |
| `mediaGridWidth` | unconsumed | `appearance::render_appearance_extras` | Form/validation/save only; files renderer uses gridWidth for all entries |
| `mediaGridHeight` | unconsumed | `appearance::render_appearance_extras` | Form/validation/save only; files renderer uses gridHeight for all entries |
| `mediaGridLinked` | unconsumed | `appearance::render_appearance_extras` | Only controls visibility of settings inputs; no geometry/link synchronization |
| `columnWidth` | consumed | `files::render_files` | Miller column width |
| `columnHeight` | consumed | `files::render_file_row` | Miller row height |
| `showHiddenFiles` | consumed | `app::set_setting → load_active → scan/list` | New generation scan; filtering reconciles selection after projection |
| `showPreviewPanel` | partial | `bootstrap / app::set_setting / files::render_files` | Showing/hiding panel works; direct false setting does not release native preview or increment generation |
| `enableSpacePreview` | consumed | `operations::quick_look` | Space path checks flag and entry preview capability |
| `enableDevTools` | unconsumed | `settings/diagnostics::render_diagnostics` | New performance diagnostics toggle saves; chrome::render_status never reads it |
| `enableMultiWindow` | consumed | `interaction::new_default` | CmdN chooses new window vs tab; explicit new-window remains available |
| `useSystemContextMenu` | consumed | `files right-click → file_actions::native_context_menu` | Real NSMenu bridge; shared FileAction capability checks |
| `wallpaperUrl` | partial | `appearance::load_wallpaper → ThumbnailService::wallpaper` | Local/HTTP(S) actual consumer; UTF8 string storage cannot represent required non-UTF8 PathRecord |
| `wallpaperBlur` | consumed | `appearance::load_wallpaper → ThumbnailService::wallpaper` | 0..100 value passed to native image normalization/blur |
| `enableGradient` | unconsumed | `appearance::render_appearance_extras` | No background render consumer found |
| `listDensity` | consumed | `files::render_file_row` | relaxed60/normal44/compact36/ultra28 |
| `contextMenuExtensions` | consumed | `extensions::extension_actions → file_actions menus → terminal::prepare_extension` | Import disables executable entries and requires review; one shared action route |
| `terminalApp` | partial | `file_actions::open_configured_terminal` | Preference consumed by terminal plan; UI discovery picker absent |
| `terminalArgs` | consumed | `file_actions::open_configured_terminal → terminal::prepare_extension` | Requires enabled command setting, nonempty command preview and confirmation; imports disable execution |
| `terminalScripts` | consumed | `settings/catalogs::render_script_settings → file_actions::open_configured_terminal` | enabled && !pendingReview filtering plus preview/confirmation |
| `customTerminalCommand` | consumed | `file_actions::open_configured_terminal → terminal::prepare_extension` | Same review/confirm route; not concatenated with raw path by UI |
| `defaultHomePath` | partial | `app::run / interaction::default_location / settings/catalogs::render_home_settings` | Startup explicit path wins; absolute default consumed; otherwise silently Favorites; no current-directory-set-home button |
| `crossWindowDropDefault` | partial | `interaction::receive_file_drop → state::interaction::drop_intent` | copy/move/ask consumed; Cmd always Move; Shift missing; frozen Cmd flip contract unmet |
| `aiOpsHistoryRetentionDays` | consumed | `services::AppServices::new / app::set_setting / operations::execute_plan` | Store purge with 1..90 validation; current AI executor does not purge per completion |
| `showFolderSizeInList` | unconsumed | `settings::render_settings` | No calls to core fs::directory_size from UI |
| `language` | partial | `i18n::apply_settings / app::apply_theme` | Selected installed pack/Builtins apply; many direct Chinese strings remain |
| `followSystemLanguage` | partial | `i18n::apply_settings → workspace::preferred_languages` | Read when applying theme; no system language change subscription |
| `languageOptions` | consumed | `settings/catalogs::read_language_pack / i18n::apply_settings` | Data-only JSON; 2MiB/key/placeholder checks; enable/remove active fallback wired |
| `customColorPalettes` | consumed | `settings/catalogs::render_palette_settings` | Validated 24 max; save/apply/delete uses stable IDs |
| `colorIcon` | unconsumed | `theme::resolve → tokens.icon` | Token assigned but no UI reader found |
| `colorSelectedFg` | consumed | `theme::resolve → files::render_file_row / chrome::sidebar_item` | List/sidebar foreground; grid uses Scheme directly so override coverage partial |
| `colorSelectedBg` | consumed | `theme::resolve → files::render_file_row / chrome::sidebar_item` | List/sidebar background; grid uses Scheme directly |
| `colorHoverFg` | consumed | `theme::resolve → files::render_file_row` | List hover foreground |
| `colorHoverBg` | consumed | `theme::resolve → files::render_file_row / chrome::sidebar_item` | List/sidebar hover background |
| `colorPanelBg` | consumed | `theme::resolve → files::render_file_row` | File row base background only; other panels use scheme directly |
| `colorTextPrimary` | consumed | `theme::resolve → files::render_file_row` | File row text |
| `colorTextSecondary` | consumed | `theme::resolve → chrome::sidebar_item / render_status` | Sidebar/status text |
| `colorBorder` | unconsumed | `theme::resolve → tokens.border` | Token assigned but no UI reader found |
| `colorDivider` | consumed | `theme::resolve → chrome::render_status` | Status border |
| `colorShadow` | unconsumed | `theme::resolve → tokens.shadow` | Token assigned but no UI reader found |
| `colorActiveIconBg` | unconsumed | `theme::resolve → tokens.active_icon` | Token assigned but no UI reader found |
| `colorTagSelected` | unconsumed | `theme::resolve → tokens.selected_tag` | Token assigned but no UI reader found; color tag UI absent |
| `colorSearchBg` | unconsumed | `theme::resolve → tokens.search` | Token assigned but no UI reader found |
| `colorAppBg` | consumed | `theme::resolve → theme::surface → appearance::workspace_background` | Workspace base surface |
| `aiProvider` | import_only | `Settings::from_legacy / import::inspect_import` | Converts legacy single provider to public provider entry |
| `aiApiKey` | import_ignored | `Settings::from_legacy / reject_secrets` | Credential deliberately omitted; user must reenter in new Keychain scope |
| `aiModel` | import_only | `Settings::from_legacy` | Public legacy model goes into converted provider |
| `aiOllamaEndpoint` | import_only | `Settings::from_legacy` | Public legacy Ollama endpoint goes into converted provider |
| `aiProviders` | consumed | `providers::render_provider_settings / AiService provider CRUD` | Public provider records; keys are SecretStore-managed; source identity tests exist |
| `aiActiveProvider` | contract_drift | `network::generate_ai` | Validation rejects invalid nonempty ID, but UI generation falls back to first enabled if active ID missing; must require explicit selection |

## Evidence handoff

- `docs/evidence/feature-coverage.csv`: exactly F001–F170; baseline/current status, concrete source references, verification status, remaining behavior and acceptance ID.
- Core evidence already on disk: `docs/evidence/core-implementation.md` and `docs/evidence/integration-fixes.md`. This audit did not rerun those checks.
- Static GPU evidence already on disk: `docs/evidence/expressive-list.png`; it establishes a rendered frame, not interaction correctness or bounded exit.
- UI owner supplies the new pointer/key event report, file-effects assertions, settings persistence, window paths, and ≤10-second capture exit evidence. Native Finder/NSMenu/AVPlayer/VoiceOver behavior needs corresponding actual observations before those claims can be accepted.
- Root supplies final build, lint/tests, signed/ad-hoc app package, and update/release limitations. No package or release result is claimed here.

Structural verification performed for these artifacts: CSV IDs are contiguous and unique (170), planned/excluded baseline statuses are preserved, every referenced source path exists, and the settings table covers every inventory key exactly once (60).
