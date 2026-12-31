use crate::state::path_suggestions::{Query, Source, Suggestion, Suggestions};
use crate::{
    app::{Explorer, location_display},
    state::{Page, projection::format_size, tags::TAG_COLORS},
    theme,
    views::{icon, scrollbars},
};
use aether_core::{CollectionId, FileEntry, Location, TagId, storage::RecentLocation};
use aether_platform::{volumes::VolumeInfo, workspace};
use gpui_kit::{base::Scrollbar, prelude::*, *};
use gpui_kit_material::prelude::*;
use std::collections::HashSet;
mod counts;
mod tags;

const GRID_WIDTH: f32 = 640.;
const GRID_GAP: f32 = 8.;

#[derive(Clone, Debug)]
pub(crate) struct HomeRecent {
    pub(crate) record: RecentLocation,
    entry: Option<FileEntry>,
    unavailable: bool,
}

pub(crate) struct HomeState {
    shortcuts: Suggestions,
    counts: counts::ShortcutCounts,
    pub(crate) recents: Vec<HomeRecent>,
    pub(crate) selected: HashSet<String>,
    pub(crate) loading: bool,
    pub(crate) busy: bool,
    pub(crate) error: Option<String>,
    generation: u64,
    scroll: UniformListScrollHandle,
    all_tags_open: bool,
}

impl Default for HomeState {
    fn default() -> Self {
        Self {
            shortcuts: Suggestions::default(),
            counts: Default::default(),
            recents: Vec::new(),
            selected: HashSet::new(),
            loading: false,
            busy: false,
            error: None,
            generation: 0,
            scroll: UniformListScrollHandle::new(),
            all_tags_open: false,
        }
    }
}

impl HomeState {
    fn receive(&mut self, (recents, shortcuts): (Vec<HomeRecent>, Vec<Suggestion>)) {
        self.counts = Default::default();
        self.shortcuts.rows = shortcuts;
        self.selected.retain(|key| {
            recents
                .iter()
                .any(|item| item.record.location.stable_key() == *key)
        });
        self.recents = recents;
    }
}

fn load_recents(
    store: &aether_core::Store,
    query: &Query,
) -> Result<(Vec<HomeRecent>, Vec<Suggestion>), crate::i18n::UiError> {
    let mut shortcuts = query.run(store, &aether_core::CancelToken::new())?;
    shortcuts.retain(|item| {
        matches!(
            item.source,
            Source::Pinned | Source::Frequent | Source::Favorite
        )
    });
    shortcuts.truncate(3);
    if shortcuts.is_empty() {
        let preferences = store.directory_preferences()?;
        for name in ["Desktop", "Downloads", "Documents"] {
            let path = query.home.join(name);
            if !preferences.contains_key(&path) && path.is_dir() {
                shortcuts.push(Suggestion {
                    path,
                    source: Source::Folder,
                });
            }
        }
    }
    store
        .recent_entries()
        .map_err(crate::i18n::UiError::from)
        .map(|records| {
            let recents = records
                .into_iter()
                .map(|record| {
                    let entry = match &record.location {
                        Location::Local(path) => FileEntry::from_path(path).ok(),
                        _ => None,
                    };
                    let unavailable =
                        matches!(record.location, Location::Local(_)) && entry.is_none();
                    HomeRecent {
                        record,
                        entry,
                        unavailable,
                    }
                })
                .collect();
            (recents, shortcuts)
        })
}

fn recent_name(item: &HomeRecent) -> String {
    item.entry
        .as_ref()
        .map(|entry| entry.display_name.clone())
        .unwrap_or_else(|| match &item.record.location {
            Location::Local(path) => path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned(),
            Location::Remote { path, .. } => path
                .rsplit('/')
                .find(|part| !part.is_empty())
                .unwrap_or(path)
                .to_owned(),
            Location::Collection(_) | Location::Snapshot(_) => {
                location_display(&item.record.location)
            }
        })
}

pub(super) fn recent_time(milliseconds: Option<i64>, language: crate::i18n::Language) -> String {
    let Some(date) = milliseconds.and_then(chrono::DateTime::from_timestamp_millis) else {
        return language.text("较早", "Earlier");
    };
    let date = date.with_timezone(&chrono::Local);
    if date.date_naive() == chrono::Local::now().date_naive() {
        format!(
            "{} {}",
            language.text("今天", "Today"),
            date.format("%H:%M")
        )
    } else {
        date.format("%m-%d %H:%M").to_string()
    }
}

impl Explorer {
    pub(crate) fn show_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_plugin_results();
        self.tab_mut().home = true;
        self.page = Page::Home;
        self.path_editing = false;
        self.more_menu = false;
        self.open_with_menu = None;
        self.workspace_focus.focus(window, cx);
        self.refresh_home(cx);
    }

    pub(crate) fn refresh_home(&mut self, cx: &mut Context<Self>) {
        self.refresh_home_recents(cx);
        self.refresh_storage(cx);
        self.refresh_sidebar_tags(cx);
    }

    fn home_directory_query(&self) -> Query {
        Query {
            text: String::new(),
            home: self.paths.home.clone(),
            current: None,
            entries: Default::default(),
            show_hidden: self.settings.bool("showHiddenFiles"),
            limit: 12,
        }
    }

    pub(crate) fn refresh_home_recents(&mut self, cx: &mut Context<Self>) {
        if self.home.busy {
            return;
        }
        self.home.loading = true;
        self.home.error = None;
        self.home.generation = self.home.generation.wrapping_add(1);
        let generation = self.home.generation;
        let store = self.services.store.clone();
        let query = self.home_directory_query();
        self.job(
            move || load_recents(&store, &query),
            move |this, result, _| {
                if this.home.generation != generation {
                    return;
                }
                this.home.loading = false;
                match result {
                    Ok(recents) => this.home.receive(recents),
                    Err(error) => this.home.error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }

    fn remove_home_recents(&mut self, all: bool, cx: &mut Context<Self>) {
        if self.home.busy || self.home.loading {
            return;
        }
        let locations = self
            .home
            .recents
            .iter()
            .filter(|item| {
                self.home
                    .selected
                    .contains(&item.record.location.stable_key())
            })
            .map(|item| item.record.location.clone())
            .collect::<Vec<_>>();
        if (!all && locations.is_empty()) || (all && self.home.recents.is_empty()) {
            return;
        }
        self.home.busy = true;
        self.home.error = None;
        self.home.generation = self.home.generation.wrapping_add(1);
        let store = self.services.store.clone();
        let query = self.home_directory_query();
        self.job(
            move || {
                let count = if all {
                    store.clear_recents().map_err(crate::i18n::UiError::from)?;
                    0
                } else {
                    store
                        .remove_recents(&locations)
                        .map_err(crate::i18n::UiError::from)?
                };
                Ok((count, load_recents(&store, &query)?))
            },
            move |this, result, cx| {
                this.home.busy = false;
                match result {
                    Ok((count, recents)) => {
                        this.home.receive(recents);
                        this.show_notice(
                            if all {
                                this.t("最近使用已清空", "Recent items cleared")
                            } else if this.language == crate::i18n::Language::Chinese {
                                format!("已移除 {count} 条最近记录")
                            } else {
                                format!("Removed {count} recent records")
                            },
                            cx,
                        );
                    }
                    Err(error) => this.home.error = Some(error),
                }
            },
            cx,
        );
        cx.notify();
    }

    fn open_home_recent(&mut self, item: HomeRecent, window: &mut Window, cx: &mut Context<Self>) {
        if item.unavailable {
            return;
        }
        let location = item.record.location;
        if let Some(entry) = item.entry {
            if entry.is_dir {
                self.navigate(location, window, cx);
            } else {
                self.job(
                    move || workspace::open(&entry.path).map_err(crate::i18n::UiError::from),
                    move |this, result, cx| match result {
                        Ok(()) => this.remember_recent(location, cx),
                        Err(error) => this.error = Some(error),
                    },
                    cx,
                );
            }
        } else {
            self.navigate(location, window, cx);
        }
    }

    pub(crate) fn render_home(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let compact = window.viewport_size().height <= px(650.);
        let busy = self.home.loading || self.home.busy;
        let selected = self.home.selected.len();
        let count = self.home.recents.len();
        let weak = cx.entity().downgrade();
        let home_directory = self.paths.home.clone();
        let all_state = if selected == 0 {
            CheckboxState::Unchecked
        } else if selected == count {
            CheckboxState::Checked
        } else {
            CheckboxState::Indeterminate
        };
        let heading = |text: String| {
            div()
                .text_size(theme::text_size(17.))
                .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                .child(text)
        };
        div()
            .id("home-page")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .p_5()
            .gap_4()
            .when(compact, |page| page.p_4().gap_3())
            .child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_size(theme::text_size(26.))
                            .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                            .child(if count > 0 {
                                self.t("继续工作", "Continue working")
                            } else {
                                self.t("首页", "Home")
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                MaterialButton::new("home-personal-folder")
                                    .variant(ButtonVariant::Text)
                                    .button_size(ButtonSize::Small)
                                    .icon(icon("folder_open"))
                                    .child(self.t("个人目录", "Home folder"))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.navigate(
                                            Location::Local(home_directory.clone()),
                                            window,
                                            cx,
                                        )
                                    }))
                                    .map(|element| {
                                        crate::ui_test::probe("home-personal-folder", element)
                                    }),
                            )
                            .child(
                                IconButton::new(
                                    "home-refresh",
                                    icon("refresh"),
                                    self.t("刷新首页", "Refresh Home"),
                                )
                                .button_size(ButtonSize::Small)
                                .disabled(busy || self.storage_loading)
                                .on_click(cx.listener(|this, _, _, cx| this.refresh_home(cx)))
                                .map(|element| crate::ui_test::probe("home-refresh", element)),
                            ),
                    ),
            )
            .when(!self.home.shortcuts.rows.is_empty(), |page| {
                page.child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .gap_2()
                        .min_w_0()
                        .max_w(px(GRID_WIDTH))
                        .w_full()
                        .children(self.home.shortcuts.rows.iter().enumerate().map(
                            |(index, item)| {
                                let path = item.path.clone();
                                let (symbol, title) = match item.source {
                                    Source::Folder if path.ends_with("Desktop") => {
                                        ("desktop_windows", self.t("桌面", "Desktop"))
                                    }
                                    Source::Folder if path.ends_with("Downloads") => {
                                        ("download", self.t("下载", "Downloads"))
                                    }
                                    Source::Folder => ("description", self.t("文稿", "Documents")),
                                    Source::Pinned => {
                                        ("push_pin", self.home.shortcuts.row_name(index))
                                    }
                                    Source::Favorite => {
                                        ("star", self.home.shortcuts.row_name(index))
                                    }
                                    _ => ("folder", self.home.shortcuts.row_name(index)),
                                };
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(crate::ui_test::probe(
                                        ("home-shortcut", index),
                                        MaterialButton::new(("home-shortcut", index))
                                            .variant(ButtonVariant::Tonal)
                                            .w_full()
                                            .min_w_0()
                                            .icon(icon(symbol))
                                            .accessibility_label(path.display().to_string())
                                            .child(div().min_w_0().truncate().child(title))
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.navigate(
                                                    Location::Local(path.clone()),
                                                    window,
                                                    cx,
                                                )
                                            })),
                                    ))
                                    .child(self.shortcut_count_button(index, cx))
                            },
                        )),
                )
            })
            .child(crate::ui_test::probe(
                "home-recents",
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .h(px(if count == 0 {
                        124.
                    } else if compact {
                        184.
                    } else {
                        230.
                    }))
                    .min_w_0()
                    .gap_2()
                    .child(if count == 0 {
                        heading(self.t("最近使用", "Recents"))
                    } else {
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        MaterialCheckbox::new(
                                            "home-select-all",
                                            self.t("选择全部最近记录", "Select all recent records"),
                                        )
                                        .state(all_state)
                                        .unselected_outline_color(
                                            color(ColorRole::OUTLINE).opacity(0.72),
                                        )
                                        .disabled(busy)
                                        .on_change(cx.listener(|this, checked, _, cx| {
                                            if *checked == CheckboxState::Checked {
                                                this.home.selected = this
                                                    .home
                                                    .recents
                                                    .iter()
                                                    .map(|item| item.record.location.stable_key())
                                                    .collect();
                                            } else {
                                                this.home.selected.clear();
                                            }
                                            cx.notify();
                                        }))
                                        .map(|element| {
                                            crate::ui_test::probe("home-select-all", element)
                                        }),
                                    )
                                    .child(heading(self.t("最近使用", "Recents")))
                                    .child(
                                        div()
                                            .text_size(theme::text_size(12.))
                                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                            .child(count.to_string()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .when(selected > 0, |actions| {
                                        actions.child(
                                            MaterialButton::new("home-remove-recents")
                                                .variant(ButtonVariant::Text)
                                                .button_size(ButtonSize::Small)
                                                .disabled(busy)
                                                .child(format!(
                                                    "{} ({selected})",
                                                    self.t("移除所选记录", "Remove selected")
                                                ))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.remove_home_recents(false, cx)
                                                }))
                                                .map(|element| {
                                                    crate::ui_test::probe(
                                                        "home-remove-recents",
                                                        element,
                                                    )
                                                }),
                                        )
                                    })
                                    .child(
                                        MaterialButton::new("home-clear-recents")
                                            .variant(ButtonVariant::Text)
                                            .button_size(ButtonSize::Small)
                                            .disabled(busy)
                                            .child(self.t("清空最近使用", "Clear recents"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.remove_home_recents(true, cx)
                                            }))
                                            .map(|element| {
                                                crate::ui_test::probe("home-clear-recents", element)
                                            }),
                                    ),
                            )
                    })
                    .when(count > 0, |section| {
                        section.child(
                            div()
                                .pl_3()
                                .text_size(theme::text_size(12.))
                                .text_color(theme::tokens().secondary)
                                .child(self.t(
                                    "移除记录会保留原文件。",
                                    "Removing records keeps the original files.",
                                )),
                        )
                    })
                    .when_some(self.home.error.as_ref(), |section, error| {
                        section.child(
                            div()
                                .px_3()
                                .py_2()
                                .text_color(color(ColorRole::ERROR))
                                .child(error.clone()),
                        )
                    })
                    .when(self.home.loading, |section| {
                        section.child(
                            div()
                                .px_3()
                                .text_size(theme::text_size(12.))
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(self.t("正在读取最近使用…", "Loading recent items…")),
                        )
                    })
                    .when(count == 0 && !self.home.loading, |section| {
                        section.child(crate::ui_test::probe(
                            "home-recents-empty",
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(icon("history").size(px(28.)))
                                .child(self.t(
                                    "打开过的文件和文件夹会显示在这里",
                                    "Files and folders you open will appear here",
                                )),
                        ))
                    })
                    .when(count > 0, |section| {
                        section.child(
                            div()
                                .relative()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .pr(px(scrollbars::GUTTER))
                                .child(
                                    uniform_list("home-recent-list", count, move |range, _, cx| {
                                        weak.update(cx, |this, cx| {
                                            range
                                                .map(|index| this.home_recent_row(index, cx))
                                                .collect()
                                        })
                                        .unwrap_or_default()
                                    })
                                    .w_full()
                                    .min_w_0()
                                    .flex_1()
                                    .min_h_0()
                                    .track_scroll(&self.home.scroll),
                                )
                                .child(scrollbars::on_hover(
                                    Scrollbar::vertical(&self.home.scroll)
                                        .id("home-recents-scrollbar")
                                        .viewport_from_layout(),
                                    "home-recents-scroll-area",
                                )),
                        )
                    }),
            ))
            .child(crate::ui_test::probe(
                "home-tags",
                div()
                    .w_full()
                    .max_w(px(GRID_WIDTH))
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .gap_2()
                    .child(heading(self.t("颜色标签", "Color tags")))
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .grid()
                            .grid_cols(4)
                            .gap(px(GRID_GAP))
                            .children(
                                TAG_COLORS
                                    .iter()
                                    .enumerate()
                                    .map(|(index, tag)| self.home_tag(index, tag, cx)),
                            )
                            .child(self.home_all_tags(cx)),
                    ),
            ))
            .child(crate::ui_test::probe(
                "home-drives",
                div()
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .gap_2()
                    .child(heading(self.t("驱动器", "Drives")))
                    .when(self.volumes.is_empty(), |section| {
                        section.child(
                            div()
                                .py_2()
                                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                .child(if self.storage_loading {
                                    self.t("正在读取磁盘…", "Loading drives…")
                                } else {
                                    self.t("暂无可用驱动器", "No drives available")
                                }),
                        )
                    })
                    .child(
                        div()
                            .id("home-drive-strip")
                            .w_full()
                            .max_w(px(GRID_WIDTH))
                            .grid()
                            .grid_cols(2)
                            .gap(px(GRID_GAP))
                            .children(self.volumes.iter().enumerate().map(|(index, volume)| {
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .child(self.home_drive(index, volume, cx))
                            })),
                    ),
            ))
            .map(|page| crate::ui_test::probe("home-page", page))
    }

    fn home_drive(&self, index: usize, volume: &VolumeInfo, cx: &mut Context<Self>) -> AnyElement {
        let tokens = theme::tokens();
        let location = Location::Local(volume.path.clone());
        let eject = volume.clone();
        let used = volume.total_bytes.saturating_sub(volume.available_bytes);
        crate::ui_test::probe(
            ("home-drive", index),
            div()
                .w_full()
                .flex_shrink_0()
                .p_3()
                .rounded(px(16.))
                .bg(tokens.block)
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(
                            MaterialButton::new(("home-drive-open", index))
                                .variant(ButtonVariant::Text)
                                .tone(ButtonTone::Neutral)
                                .text_color(tokens.text)
                                .button_size(ButtonSize::Small)
                                .flex_1()
                                .min_w_0()
                                .px_1()
                                .accessibility_label(volume.name.clone())
                                .icon(icon("hard_drive"))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                        .child(volume.name.clone()),
                                )
                                .child(icon("chevron_right").size(px(16.)).color(tokens.secondary))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, _| this.press_directory_click()),
                                )
                                .on_click(cx.listener(
                                    move |this, event: &ClickEvent, window, cx| {
                                        if !this.click_directory(
                                            location.clone(),
                                            event,
                                            window,
                                            cx,
                                        ) {
                                            this.navigate(location.clone(), window, cx);
                                        }
                                    },
                                ))
                                .map(|element| {
                                    crate::ui_test::probe(("home-drive-open", index), element)
                                }),
                        )
                        .when(volume.can_eject, |row| {
                            row.child(
                                IconButton::new(
                                    ("home-drive-eject", index),
                                    icon("eject"),
                                    format!(
                                        "{} {}",
                                        self.t("弹出磁盘", "Eject volume"),
                                        volume.name
                                    ),
                                )
                                .button_size(ButtonSize::ExtraSmall)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.request_volume_eject(eject.clone(), window, cx)
                                }))
                                .map(|element| {
                                    crate::ui_test::probe(("home-drive-eject", index), element)
                                }),
                            )
                        }),
                )
                .child(
                    div()
                        .h(px(5.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(tokens.inset)
                        .child(
                            div()
                                .h_full()
                                .rounded_full()
                                .w(relative(if volume.total_bytes > 0 {
                                    used as f32 / volume.total_bytes as f32
                                } else {
                                    0.
                                }))
                                .bg(color(ColorRole::PRIMARY)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_size(theme::text_size(12.))
                        .text_color(tokens.secondary)
                        .child(self.t("可用", "Free"))
                        .child(
                            div()
                                .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                .text_color(tokens.text)
                                .child(format_size(Some(volume.available_bytes))),
                        )
                        .child(format!("/ {}", format_size(Some(volume.total_bytes)))),
                ),
        )
        .into_any_element()
    }

    fn home_recent_row(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.home.recents.get(index) else {
            return div().into_any_element();
        };
        let name = recent_name(item);
        let path = location_display(&item.record.location);
        let selected_key = item.record.location.stable_key();
        let checked = self.home.selected.contains(&selected_key);
        let tokens = theme::tokens();
        let alternate = !item.unavailable
            && index % 2 == 1
            && self.settings.bool("alternatingFileRows")
            && !theme::exact_palette_colors(&self.settings);
        let (name_color, detail_color) = if checked {
            (tokens.selected_fg, tokens.selected_fg)
        } else if item.unavailable {
            let muted = tokens.text.opacity(0.38);
            (muted, muted)
        } else {
            (tokens.text, tokens.secondary)
        };
        let open_item = item.clone();
        let height = (f32::from(theme::text_size(14.)) + 24.).max(44.);
        crate::ui_test::probe(
            ("home-recent-row", index),
            div()
                .w_full()
                .h(px(height))
                .flex()
                .items_center()
                .min_w_0()
                .gap_2()
                .pr_2()
                .rounded(px(10.))
                .bg(if checked {
                    tokens.selected_bg
                } else if alternate {
                    tokens.text.opacity(0.035)
                } else {
                    rgba(0)
                })
                .when(!checked && !item.unavailable, |row| {
                    row.hover(move |style| style.bg(tokens.hover_bg))
                })
                .child(
                    MaterialCheckbox::new(
                        ("home-recent-check", index),
                        format!("{} {name}", self.t("选择", "Select")),
                    )
                    .checked(checked)
                    .unselected_outline_color(color(ColorRole::OUTLINE).opacity(0.72))
                    .disabled(self.home.loading || self.home.busy)
                    .on_change(cx.listener(move |this, value, _, cx| {
                        if *value == CheckboxState::Checked {
                            this.home.selected.insert(selected_key.clone());
                        } else {
                            this.home.selected.remove(&selected_key);
                        }
                        cx.notify();
                    }))
                    .map(|element| crate::ui_test::probe(("home-recent-check", index), element)),
                )
                .child(
                    item.entry
                        .as_ref()
                        .map(|entry| self.file_icon_element(entry, 28.))
                        .unwrap_or_else(|| {
                            icon(if item.unavailable {
                                "description"
                            } else {
                                "cloud"
                            })
                            .size(px(24.))
                            .color(detail_color)
                            .into_any_element()
                        }),
                )
                .child(
                    gpui_kit::base::Button::new(("home-recent-open", index))
                        .flex()
                        .items_center()
                        .px_4()
                        .rounded_md()
                        .cursor_pointer()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .h(px(height - 4.))
                        .disabled(item.unavailable)
                        .accessibility_label(format!("{} {name}", self.t("打开", "Open")))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(32.))
                                .child(
                                    div()
                                        .min_w_0()
                                        .max_w(relative(0.5))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .text_size(theme::text_size(14.))
                                        .text_color(name_color)
                                        .child(div().min_w_0().truncate().child(name))
                                        .children(self.file_tag_marks(
                                            &item.record.location,
                                            "home",
                                            1.,
                                        ))
                                        .map(|element| {
                                            crate::ui_test::probe(
                                                ("home-recent-name", index),
                                                element,
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(theme::text_size(12.))
                                        .text_color(detail_color)
                                        .child(path)
                                        .map(|element| {
                                            crate::ui_test::probe(
                                                ("home-recent-path", index),
                                                element,
                                            )
                                        }),
                                ),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, _| this.press_directory_click()),
                        )
                        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                            if open_item.entry.as_ref().is_some_and(|entry| entry.is_dir)
                                && this.click_directory(
                                    open_item.record.location.clone(),
                                    event,
                                    window,
                                    cx,
                                )
                            {
                                return;
                            }
                            this.open_home_recent(open_item.clone(), window, cx)
                        }))
                        .map(|element| crate::ui_test::probe(("home-recent-open", index), element)),
                )
                .child(crate::ui_test::probe(
                    ("home-recent-time", index),
                    div()
                        .w(px(112.))
                        .flex_shrink_0()
                        .text_right()
                        .text_size(theme::text_size(12.))
                        .text_color(detail_color)
                        .child(if item.unavailable {
                            self.t("暂时不可用", "Unavailable")
                        } else {
                            recent_time(item.record.opened_at_ms, self.language)
                        }),
                )),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Location, Query, load_recents};
    #[test]
    fn home_shortcuts_respect_pins_ignored_folders_and_clear_history() {
        use aether_core::storage::DirectoryPreference;
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let store = aether_core::Store::open_memory().unwrap();
        let query = Query {
            text: String::new(),
            home: home.to_owned(),
            current: None,
            entries: Default::default(),
            show_hidden: false,
            limit: 12,
        };
        for name in ["Desktop", "Downloads", "Projects", "Pinned"] {
            std::fs::create_dir(home.join(name)).unwrap();
        }
        store
            .set_directory_preference(&home.join("Desktop"), Some(DirectoryPreference::Ignored))
            .unwrap();
        let paths = || {
            load_recents(&store, &query)
                .unwrap()
                .1
                .into_iter()
                .map(|s| s.path)
                .collect::<Vec<_>>()
        };
        assert_eq!(paths(), [home.join("Downloads")]);
        store
            .set_directory_preference(&home.join("Pinned"), Some(DirectoryPreference::Pinned))
            .unwrap();
        for name in ["Projects", "Projects", "Desktop", "Desktop"] {
            store
                .record_recent(&Location::Local(home.join(name)))
                .unwrap();
        }
        assert_eq!(paths(), [home.join("Pinned"), home.join("Projects")]);
        store.clear_recents().unwrap();
        assert_eq!(paths(), [home.join("Pinned")]);
    }
}
