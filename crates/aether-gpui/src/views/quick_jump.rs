//! Keyboard-first navigation across saved, recent and currently open locations.
use crate::{
    app::{Dialog, Explorer, location_display},
    state::{
        location_title,
        quick_jump::{QuickJumpSearchText, settings_query},
    },
    theme,
    views::{icon, native::Windows, settings::search_catalog},
};
use aether_core::Location;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use std::collections::HashMap;

const MAX_VISIBLE_LIMIT: usize = 8;

#[derive(Clone)]
pub enum QuickJumpTarget {
    Location,
    Tab {
        window: AnyWindowHandle,
        tab_id: u64,
    },
}

#[derive(Clone)]
pub struct QuickJumpEntry {
    pub text: QuickJumpSearchText,
    pub location: Location,
    pub target: QuickJumpTarget,
    pub unavailable: bool,
}

#[derive(Default)]
pub struct QuickJumpState {
    pub entries: Vec<QuickJumpEntry>,
    pub visible: Vec<usize>,
    pub selected: usize,
    pub query: String,
    pub loading: bool,
    pub generation: u64,
}

impl QuickJumpState {
    pub fn begin(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.entries.clear();
        self.visible.clear();
        self.selected = 0;
        self.query.clear();
        self.loading = true;
        self.generation
    }
    pub fn replace_entries(&mut self, entries: Vec<QuickJumpEntry>) {
        self.entries = entries;
        // 收藏异步返回时不要重置用户刚选中的设置。
        if settings_query(&self.query).is_none() {
            self.refresh_visible();
        }
    }
    pub fn set_query(&mut self, query: String) {
        if self.query != query {
            self.query = query;
            self.refresh_visible();
        }
    }
    fn refresh_visible(&mut self) {
        self.selected = 0;
        if settings_query(&self.query).is_some() {
            self.visible.clear();
            return;
        }
        let texts = self
            .entries
            .iter()
            .map(|entry| entry.text.clone())
            .collect::<Vec<_>>();
        self.visible = crate::state::quick_jump::visible_indices(&texts, &self.query);
    }
    pub fn move_selection(&mut self, direction: isize, visible_limit: usize) {
        let count = self.visible.len().min(visible_limit);
        self.selected = crate::state::quick_jump::move_selection(self.selected, count, direction);
    }
    pub fn select_visible(&mut self, row: usize, visible_limit: usize) {
        if row < self.visible.len().min(visible_limit) {
            self.selected = row;
        }
    }
    pub fn selected_entry(&self) -> Option<&QuickJumpEntry> {
        self.visible
            .get(self.selected)
            .and_then(|index| self.entries.get(*index))
    }
    pub fn close(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.entries.clear();
        self.visible.clear();
        self.selected = 0;
        self.query.clear();
        self.loading = false;
    }
}

#[derive(Clone)]
struct SavedLocation {
    location: Location,
    favorite: bool,
    recent: bool,
    unavailable: bool,
}

fn add_saved_location(
    locations: &mut Vec<(Location, bool, bool)>,
    indices: &mut HashMap<String, usize>,
    location: Location,
    favorite: bool,
    recent: bool,
) {
    let key = location.stable_key();
    if let Some(index) = indices.get(&key).copied() {
        locations[index].1 |= favorite;
        locations[index].2 |= recent;
    } else {
        indices.insert(key, locations.len());
        locations.push((location, favorite, recent));
    }
}

fn saved_locations(favorites: Vec<Location>, recents: Vec<Location>) -> Vec<SavedLocation> {
    let mut locations = Vec::new();
    let mut indices = HashMap::new();
    for location in favorites.into_iter().take(500) {
        add_saved_location(&mut locations, &mut indices, location, true, false);
    }
    for location in recents.into_iter().take(500) {
        add_saved_location(&mut locations, &mut indices, location, false, true);
    }
    locations
        .into_iter()
        .filter_map(|(location, favorite, recent)| {
            let unavailable = match &location {
                Location::Local(path) => match std::fs::metadata(path) {
                    Ok(metadata) if metadata.is_dir() => false,
                    Ok(_) => return None,
                    Err(_) if favorite => true,
                    Err(_) => return None,
                },
                Location::Remote { .. } => false,
                Location::Collection(_) | Location::Snapshot(_) => return None,
            };
            Some(SavedLocation {
                location,
                favorite,
                recent,
                unavailable,
            })
        })
        .collect()
}

fn saved_source(favorite: bool, recent: bool, unavailable: bool) -> String {
    let mut source = match (favorite, recent) {
        (true, true) => crate::i18n::text("收藏 · 最近使用", "Favorites · Recent"),
        (true, false) => crate::i18n::text("收藏", "Favorites"),
        (false, true) => crate::i18n::text("最近使用", "Recent"),
        (false, false) => String::new(),
    };
    if unavailable {
        source.push_str(&crate::i18n::text(" · 当前不可达", " · Unavailable"));
    }
    source
}

fn merge_source(existing: &str, extra: &str) -> String {
    let mut parts = existing.split(" · ").map(str::to_owned).collect::<Vec<_>>();
    for part in extra.split(" · ") {
        if !parts.iter().any(|existing| existing == part) {
            parts.push(part.to_owned());
        }
    }
    parts.join(" · ")
}

impl Explorer {
    pub fn show_quick_jump(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_quick_jump_with_query(String::new(), window, cx);
    }

    pub(crate) fn show_quick_jump_with_query(
        &mut self,
        query: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some() {
            return;
        }
        self.assets.dialog_scroll.set_offset(Point::default());
        self.dialog = Some(Dialog::QuickJump);
        self.dialog_error = None;
        self.more_menu = false;
        let placeholder = self.t(
            "搜索文件夹、标签与最近位置",
            "Search folders, tags and recent locations",
        );
        self.quick_jump_input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx)
        });
        self.open_with_menu = None;
        let generation = self.quick_jump.begin();
        self.quick_jump.set_query(query.clone());
        let current_window = window.window_handle();
        let current_window_id = current_window.window_id();
        let mut open_tabs = Vec::new();
        let mut ordered_tabs = (0..self.tabs.len()).collect::<Vec<_>>();
        ordered_tabs.sort_by_key(|index| usize::from(*index != self.active_tab));
        for index in ordered_tabs {
            let tab = &self.tabs[index];
            let location = tab.pane().location.clone();
            let source = crate::i18n::text(
                &format!("当前窗口 · 标签 {}", index + 1),
                &format!("This window · Tab {}", index + 1),
            );
            let detail = format!(
                "{} {} · {}",
                self.t("标签", "Tab"),
                index + 1,
                location_display(&location)
            );
            open_tabs.push(QuickJumpEntry {
                text: QuickJumpSearchText::new(location_title(&location), detail, source),
                location: location.clone(),
                target: QuickJumpTarget::Tab {
                    window: current_window,
                    tab_id: tab.id,
                },
                unavailable: false,
            });
        }

        let registered = cx.global::<Windows>().0.clone();
        for (window_number, (handle, weak)) in registered.into_iter().enumerate() {
            if handle.window_id() == current_window_id {
                continue;
            }
            let Some(entity) = weak.upgrade() else {
                continue;
            };
            let other = entity.read(cx);
            for (index, tab) in other.tabs.iter().enumerate() {
                let location = tab.pane().location.clone();
                let source = crate::i18n::text(
                    &format!("窗口 {} · 标签 {}", window_number + 1, index + 1),
                    &format!("Window {} · Tab {}", window_number + 1, index + 1),
                );
                let detail = format!(
                    "{} {} · {}",
                    self.t("标签", "Tab"),
                    index + 1,
                    location_display(&location)
                );
                open_tabs.push(QuickJumpEntry {
                    text: QuickJumpSearchText::new(location_title(&location), detail, source),
                    location: location.clone(),
                    target: QuickJumpTarget::Tab {
                        window: handle,
                        tab_id: tab.id,
                    },
                    unavailable: false,
                });
            }
        }
        let open_locations = open_tabs
            .iter()
            .map(|entry| entry.location.stable_key())
            .collect::<std::collections::HashSet<_>>();
        self.quick_jump.replace_entries(open_tabs);
        self.quick_jump_input
            .update(cx, |input, cx| input.set_value(query, window, cx));
        let input_focus = self.quick_jump_input.focus_handle(cx).clone();
        cx.on_next_frame(window, move |this, window, cx| {
            if this.dialog == Some(Dialog::QuickJump) {
                window.defer(cx, move |window, cx| input_focus.focus(window, cx));
            }
        });

        let store = self.services.store.clone();
        self.job(
            move || {
                let favorites = store.favorites().map_err(crate::i18n::UiError::from)?;
                let recents = store.recents().map_err(crate::i18n::UiError::from)?;
                Ok(saved_locations(favorites, recents))
            },
            move |this, result, cx| {
                if this.dialog != Some(Dialog::QuickJump)
                    || this.quick_jump.generation != generation
                {
                    return;
                }
                this.quick_jump.loading = false;
                match result {
                    Ok(saved) => {
                        let mut entries = this.quick_jump.entries.clone();
                        for candidate in saved {
                            let key = candidate.location.stable_key();
                            let source = saved_source(
                                candidate.favorite,
                                candidate.recent,
                                candidate.unavailable,
                            );
                            if open_locations.contains(&key) {
                                for entry in &mut entries {
                                    if entry.location.stable_key() == key {
                                        let combined = merge_source(&entry.text.source, &source);
                                        entry.text = QuickJumpSearchText::new(
                                            entry.text.title.clone(),
                                            entry.text.detail.clone(),
                                            combined,
                                        );
                                    }
                                }
                                continue;
                            }
                            let detail = location_display(&candidate.location);
                            entries.push(QuickJumpEntry {
                                text: QuickJumpSearchText::new(
                                    location_title(&candidate.location),
                                    detail,
                                    source,
                                ),
                                location: candidate.location,
                                target: QuickJumpTarget::Location,
                                unavailable: candidate.unavailable,
                            });
                        }
                        this.quick_jump.replace_entries(entries);
                    }
                    Err(error) => this.dialog_error = Some(error),
                }
                cx.notify();
            },
            cx,
        );
        cx.notify();
    }

    fn quick_settings(&self) -> Option<Vec<search_catalog::Hit>> {
        settings_query(&self.quick_jump.query)?;
        Some(search_catalog::search(
            &self.quick_jump.query,
            &self.settings,
            &self.assets.materials,
        ))
    }

    pub fn activate_quick_jump(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog != Some(Dialog::QuickJump) {
            return;
        }
        if let Some(hits) = self.quick_settings() {
            if let Some(&hit) = hits.get(self.quick_jump.selected) {
                self.close_dialog(window, cx);
                self.jump_to_setting(hit, window, cx);
            }
            return;
        }
        let Some(entry) = self.quick_jump.selected_entry().cloned() else {
            return;
        };
        if entry.unavailable {
            self.dialog_error = Some(self.t(
                "该收藏目录当前不可达，请检查磁盘或连接。",
                "This favorite location is unavailable. Check the disk or connection.",
            ));
            cx.notify();
            return;
        }
        match entry.target {
            QuickJumpTarget::Location => {
                self.close_dialog(window, cx);
                self.navigate(entry.location, window, cx);
            }
            QuickJumpTarget::Tab {
                window: target,
                tab_id,
            } => {
                let target_id = target.window_id();
                if target_id == window.window_handle().window_id() {
                    let Some(index) = self.tabs.iter().position(|tab| tab.id == tab_id) else {
                        self.dialog_error = Some(self.t(
                            "该标签已关闭，请重新搜索。",
                            "That tab has closed. Search again.",
                        ));
                        cx.notify();
                        return;
                    };
                    self.close_dialog(window, cx);
                    self.activate_tab(index, window, cx);
                    return;
                }
                self.close_dialog(window, cx);
                let registered = cx.global::<Windows>().0.clone();
                let Some((handle, weak)) = registered
                    .into_iter()
                    .find(|(handle, _)| handle.window_id() == target_id)
                else {
                    self.error = Some(self.t("该窗口已关闭。", "That window has closed."));
                    cx.notify();
                    return;
                };
                let Some(entity) = weak.upgrade() else {
                    self.error = Some(self.t("该窗口已关闭。", "That window has closed."));
                    cx.notify();
                    return;
                };
                match handle.update(cx, |_, target_window, cx| {
                    entity.update(cx, |this, cx| {
                        let Some(index) = this.tabs.iter().position(|tab| tab.id == tab_id) else {
                            return false;
                        };
                        this.activate_tab(index, target_window, cx);
                        target_window.activate_window();
                        true
                    })
                }) {
                    Ok(true) => {}
                    _ => {
                        self.error = Some(self.t(
                            "该标签已关闭，请重新搜索。",
                            "That tab has closed. Search again.",
                        ));
                        cx.notify();
                    }
                }
            }
        }
    }

    pub fn render_quick_jump(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let visible_limit = if window.viewport_size().height <= px(620.) {
            5
        } else {
            MAX_VISIBLE_LIMIT
        };
        let settings = self.quick_settings();
        let setting_count = settings.as_ref().map(Vec::len);
        let mut content = div()
            .id("quick-jump-content")
            .key_context("QuickJump")
            .track_focus(&self.quick_jump_input.focus_handle(cx))
            .flex()
            .flex_col()
            .gap_2()
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.modifiers.modified() || this.dialog != Some(Dialog::QuickJump) {
                    return;
                }
                let direction = match event.keystroke.key.as_str() {
                    "up" => -1,
                    "down" => 1,
                    _ => return,
                };
                if let Some(count) = setting_count {
                    this.quick_jump.selected = crate::state::quick_jump::move_selection(
                        this.quick_jump.selected,
                        count,
                        direction,
                    );
                } else {
                    this.quick_jump.move_selection(direction, visible_limit);
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                SearchField::new(&self.quick_jump_input)
                    .id("quick-jump-input")
                    .leading(icon("search").size(px(18.)))
                    .field_style(SearchFieldStyle::Surface)
                    .h(px(f32::from(theme::text_size(20.)) + 20.))
                    .rounded(px(12.))
                    .bg(theme::tokens().search)
                    .border_1()
                    .border_color(color(ColorRole::OUTLINE))
                    .map(|field| crate::ui_test::probe("quick-jump-search-field", field)),
            );
        content = if let Some(hits) = settings {
            self.quick_setting_rows(content, &hits, visible_limit, cx)
        } else {
            self.quick_location_rows(content, visible_limit, cx)
        };
        content = content.child(
            div()
                .pt_1()
                .text_size(px(11.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t(
                    "↑ ↓ 选择 · Enter 前往 · Esc 关闭",
                    "↑ ↓ Select · Enter Go · Esc Close",
                ))
                .when(setting_count.is_none(), |hint| {
                    hint.child(format!("    s:: {}", self.t("搜索设置", "Search settings")))
                })
                .when_some(
                    setting_count.filter(|n| *n > visible_limit),
                    |hint, count| {
                        hint.child(format!("    {} / {count}", self.quick_jump.selected + 1))
                    },
                ),
        );
        content.into_any_element()
    }

    fn quick_setting_rows(
        &self,
        mut content: Stateful<Div>,
        hits: &[search_catalog::Hit],
        visible_limit: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let start = self
            .quick_jump
            .selected
            .saturating_sub(visible_limit / 2)
            .min(hits.len().saturating_sub(visible_limit));
        if hits.is_empty() {
            let hint = if settings_query(&self.quick_jump.query) == Some("") {
                self.t(
                    "试试“壁纸”“字体”或“快捷键”",
                    "Try wallpaper, font or shortcuts",
                )
            } else {
                self.t("没有匹配的结果", "No matching results")
            };
            content = content.child(div().py_5().text_size(px(13.)).child(hint));
        }
        for (row, hit) in hits.iter().enumerate().skip(start).take(visible_limit) {
            let (_, zh, en) = super::settings::SECTIONS[hit.group.section];
            let label = hit.label(&self.assets.materials);
            let section = self.t(zh, en);
            content = content.child(
                MaterialButton::new(("quick-setting", row))
                    .variant(if row == self.quick_jump.selected {
                        ButtonVariant::Tonal
                    } else {
                        ButtonVariant::Text
                    })
                    .w_full()
                    .min_w_0()
                    .justify_start()
                    .gap_3()
                    .icon(icon(if hit.group.section == 7 {
                        "menu_book"
                    } else {
                        "settings"
                    }))
                    .accessibility_label(format!("{label} · {section}"))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(label),
                    )
                    .child(div().text_size(px(12.)).child(section))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.quick_jump.selected = row;
                        this.activate_quick_jump(window, cx);
                    }))
                    .map(|button| {
                        crate::ui_test::probe(format!("quick-setting-{}", hit.key), button)
                    }),
            );
        }

        content
    }

    fn quick_location_rows(
        &self,
        mut content: Stateful<Div>,
        visible_limit: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let rows = self
            .quick_jump
            .visible
            .iter()
            .take(visible_limit)
            .copied()
            .enumerate()
            .collect::<Vec<_>>();
        if self.quick_jump.loading {
            content = content.child(
                div()
                    .text_size(px(12.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "正在读取收藏与最近位置…",
                        "Loading favorites and recent locations…",
                    )),
            );
        }
        if rows.is_empty() && !self.quick_jump.loading {
            content = content.child(
                div()
                    .py_5()
                    .text_size(px(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "没有匹配的已知目录或标签。试试名称或上级路径；这里不会搜索整块磁盘。",
                        "No known folder or tab matches. Try its name or parent path; this search does not scan the disk.",
                    )),
            );
        }
        content = content.children(rows.into_iter().map(|(row, index)| {
            let entry = &self.quick_jump.entries[index];
            let selected = row == self.quick_jump.selected;
            let title = entry.text.title.clone();
            let detail = entry.text.detail.clone();
            let source = entry.text.source.clone();
            div()
                .id(("quick-jump-row", row))
                .h(px(f32::from(theme::text_size(26.)) + 10.))
                .px_3()
                .rounded(px(10.))
                .flex()
                .items_center()
                .gap_3()
                .when(selected, |row| {
                    row.bg(color(ColorRole::SECONDARY_CONTAINER))
                })
                .hover(|style| style.bg(color(ColorRole::SURFACE_CONTAINER_HIGH)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.quick_jump.select_visible(row, visible_limit);
                    this.activate_quick_jump(window, cx);
                }))
                .child(
                    icon("folder")
                        .size(px(18.))
                        .color(color(ColorRole::ON_SURFACE_VARIANT)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(detail),
                        ),
                )
                .child(
                    div()
                        .max_w(px(132.))
                        .text_size(px(10.))
                        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .child(source),
                )
        }));
        if self.quick_jump.visible.len() > visible_limit {
            content = content.child(
                div()
                    .text_size(px(11.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(
                        "结果较多，继续输入名称或路径以缩小范围。",
                        "More results are available; type a name or path to narrow the list.",
                    )),
            );
        }
        content
    }
}

#[cfg(test)]
mod tests {
    use super::{Location, saved_locations};
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            let path = std::env::temp_dir()
                .join(format!("aether-quick-jump-{}-{unique}", std::process::id()));
            fs::create_dir_all(&path).expect("create test directory");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn saved_locations_deduplicate_without_losing_sources_and_keep_only_offline_favorites() {
        let temp = TempDir::new();
        let favorite_and_recent = temp.0.join("both");
        let favorite_offline = temp.0.join("offline-favorite");
        let recent_offline = temp.0.join("offline-recent");
        fs::create_dir(&favorite_and_recent).unwrap();
        fs::create_dir(&favorite_offline).unwrap();
        fs::create_dir(&recent_offline).unwrap();
        let both = Location::Local(favorite_and_recent.clone());
        let offline_favorite = Location::Local(favorite_offline.clone());
        let offline_recent = Location::Local(recent_offline.clone());

        fs::remove_dir(&favorite_offline).unwrap();
        fs::remove_dir(&recent_offline).unwrap();

        let locations = saved_locations(
            vec![offline_favorite.clone(), both.clone()],
            vec![offline_recent, both],
        );

        assert_eq!(locations.len(), 2);
        assert_eq!(locations[0].location, offline_favorite);
        assert!(locations[0].favorite);
        assert!(!locations[0].recent);
        assert!(locations[0].unavailable);
        assert_eq!(locations[1].location, Location::Local(favorite_and_recent));
        assert!(locations[1].favorite && locations[1].recent);
        assert!(!locations[1].unavailable);
    }
}
