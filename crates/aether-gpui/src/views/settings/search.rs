//! 设置搜索与导航的窗口内状态；不读取测试探针，不修改 Settings。
use super::{
    search_catalog::{self, Hit, Reveal},
    *,
};
use gpui_kit::base::{ElementExt, input::InputEvent};
use std::{cell::Cell, collections::BTreeSet, rc::Rc, time::Duration};

#[derive(Default)]
pub(crate) struct SettingsSearch {
    pub(crate) quick_access: Option<Vec<usize>>,
    pub(crate) visited_section: Option<usize>,
    pub query: String,
    pub selected: usize,
    pub highlighted: Option<&'static str>,
    pub pending: Rc<Cell<Option<&'static str>>>,
    pub(super) reveal: Option<(Reveal, &'static str)>,
    pub(super) scroll: ScrollHandle,
    pub(super) results_scroll: ScrollHandle,
    // 导航临时状态随当前窗口存活，离开设置页面也保留，不写入用户偏好。
    pub(super) content_scroll: [ScrollHandle; super::SECTIONS.len()],
    pub(super) navigation_scroll: ScrollHandle,
    pub(super) saved_palettes_scroll: ScrollHandle,
    pub(super) expanded_sections: Option<Entity<BTreeSet<usize>>>,
    pub(super) advanced_colors: Option<Entity<bool>>,
    pub(super) active_color: Option<Entity<Option<&'static str>>>,
    pub(super) palette_library: Option<Entity<bool>>,
    pub(crate) theme_time: Option<Entity<TimePickerState>>,
    pub(super) fonts_open: Option<Entity<bool>>,
    pub(super) guide_expanded: Option<Entity<BTreeSet<usize>>>,
    reveal_selected: Rc<Cell<bool>>,
    generation: u64,
}

impl SettingsSearch {
    pub fn active(&self) -> bool {
        !self.query.trim().is_empty()
    }
}

impl Explorer {
    pub(crate) fn settings_search_subscription(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe_in(
            &self.form["settings-search"],
            window,
            |this, input, event, window, cx| match event {
                InputEvent::Change => {
                    let value = input.read(cx).value().to_string();
                    if this.settings_search.query != value {
                        this.settings_search
                            .results_scroll
                            .set_offset(Point::default());
                        this.settings_search.query = value;
                        this.settings_search.selected = 0;
                        this.settings_search.reveal_selected.set(false);
                        this.settings_search.highlighted = None;
                        this.settings_search.pending.set(None);
                        this.settings_search.reveal = None;
                        this.settings_search.generation += 1;
                        cx.notify();
                    }
                }
                InputEvent::Focus => {
                    if this.shortcut_edit.take().is_some() {
                        this.shortcut_error = None;
                        cx.notify();
                    }
                }
                InputEvent::PressEnter { .. } => {
                    if let Some(hit) = search_catalog::search(
                        &this.settings_search.query,
                        &this.settings,
                        &this.assets.materials,
                    )
                    .get(this.settings_search.selected)
                    .copied()
                    {
                        this.jump_to_setting(hit, window, cx);
                    }
                }
                _ => {}
            },
        )
    }

    pub(in crate::views) fn clear_settings_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings_search.query.clear();
        self.settings_search.selected = 0;
        self.settings_search.reveal_selected.set(false);
        self.settings_search.highlighted = None;
        self.settings_search.pending.set(None);
        self.settings_search.reveal = None;
        self.settings_search.generation += 1;
        self.form["settings-search"].update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    pub(in crate::views) fn open_plugin_discovery(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clear_settings_search(window, cx);
        self.visit_settings_section(8);
        self.settings_search.content_scroll[8].set_offset(Point::default());
        self.plugin_editor.category = crate::views::plugins::PluginCategory::Discover;
        self.plugin_editor.checked.clear();
        self.workspace_focus.focus(window, cx);
    }

    pub(in crate::views) fn jump_to_setting(
        &mut self,
        hit: Hit,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.clear_settings_search(window, cx);
        self.page = crate::state::Page::Settings;
        self.visit_settings_section(hit.group.section);
        if hit.key == "pluginDiscovery" {
            self.plugin_editor.category = crate::views::plugins::PluginCategory::Discover;
            self.plugin_editor.checked.clear();
        } else if hit.key == "iconPlugins"
            || (hit.group.section == 8
                && self.plugin_editor.category == crate::views::plugins::PluginCategory::Discover)
        {
            self.plugin_editor.category = crate::views::plugins::PluginCategory::Official;
            self.plugin_editor.checked.clear();
        }
        self.settings_search.reveal = Some((hit.group.reveal, hit.key));
        self.settings_search.highlighted = Some(hit.target());
        self.settings_search.pending.set(Some(hit.target()));
        self.settings_search.generation += 1;
        let generation = self.settings_search.generation;
        self.workspace_focus.focus(window, cx);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            let _ = this.update(cx, |this, cx| {
                if this.settings_search.generation == generation {
                    this.settings_search.highlighted = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(in crate::views) fn setting_anchor(
        &self,
        key: &'static str,
        content: impl IntoElement,
    ) -> AnyElement {
        let pending = self.settings_search.pending.clone();
        let scroll = self.settings_search.scroll.clone();
        div()
            .id(format!("settings-target-{key}"))
            .relative()
            .w_full()
            .min_w_0()
            .when(self.settings_search.highlighted == Some(key), |row| {
                row.border_1()
                    .border_color(color(ColorRole::PRIMARY))
                    .rounded(px(14.))
            })
            .child(content)
            .on_prepaint(move |bounds, window, _| {
                if pending.get() == Some(key) {
                    let viewport = scroll.bounds();
                    let visible_height = bounds.size.height.min(viewport.size.height - px(80.));
                    if viewport.size.height > px(80.)
                        && bounds.top() >= viewport.top()
                        && bounds.top() + visible_height <= viewport.bottom()
                    {
                        pending.set(None);
                        return;
                    }
                    let scroll = scroll.clone();
                    let pending = pending.clone();
                    let offset = scroll.offset().y;
                    // prepaint 只收集坐标，下一帧再滚动，避免本帧布局覆盖定位。
                    window.on_next_frame(move |window, _| {
                        if pending.get() == Some(key) {
                            let y = offset + scroll.bounds().top() + px(40.) - bounds.top();
                            scroll.set_offset(point(px(0.), y.min(px(0.))));
                            window.refresh();
                        }
                    });
                }
            })
            .map(|row| crate::ui_test::probe(format!("settings-target-{key}"), row))
    }

    pub(super) fn render_settings_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let input = self.form["settings-search"].clone();
        let placeholder = self.t("搜索设置", "Search settings");
        if input.read(cx).presentation().placeholder().as_ref() != placeholder {
            input.update(cx, |input, cx| {
                input.set_placeholder(placeholder, window, cx)
            });
        }
        let mut field = SearchField::new(&input)
            .id("settings-search-field")
            .field_style(SearchFieldStyle::Surface)
            .leading(icon("search").size(px(20.)))
            .h(px(44.));
        if !self.settings_search.query.is_empty() {
            field = field.trailing(
                IconButton::new(
                    "settings-search-clear",
                    icon("close"),
                    self.t("清空搜索", "Clear search"),
                )
                .button_size(ButtonSize::Small)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.clear_settings_search(window, cx);
                    this.form["settings-search"]
                        .focus_handle(cx)
                        .focus(window, cx);
                }))
                .map(|button| crate::ui_test::probe("settings-search-clear", button)),
            );
        }
        div()
            .w_full()
            .min_w_0()
            .pb_2()
            .capture_any_mouse_down(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                // 同一帧内离开并重新聚焦时，InputEvent::Focus 可能被合并。
                if event.button == MouseButton::Left && this.shortcut_edit.take().is_some() {
                    this.shortcut_error = None;
                    cx.notify();
                }
            }))
            .child(field)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "up" | "down" => {
                        let count = search_catalog::search(
                            &this.settings_search.query,
                            &this.settings,
                            &this.assets.materials,
                        )
                        .len();
                        if count > 0 {
                            this.settings_search.selected = if event.keystroke.key == "down" {
                                (this.settings_search.selected + 1) % count
                            } else {
                                (this.settings_search.selected + count - 1) % count
                            };
                            this.settings_search.reveal_selected.set(true);
                            cx.notify();
                        }
                        cx.stop_propagation();
                        window.prevent_default();
                    }
                    _ => {}
                }
            }))
            .map(|field| crate::ui_test::probe("settings-search", field))
    }

    pub(super) fn render_settings_search_results(&self, cx: &mut Context<Self>) -> AnyElement {
        let hits = search_catalog::search(
            &self.settings_search.query,
            &self.settings,
            &self.assets.materials,
        );
        let count = hits.len();
        let mut results = div().w_full().min_w_0().flex().flex_col().gap_2().child(
            div()
                .pb_2()
                .text_size(theme::text_size(14.))
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t(
                    "上下键选择，Enter 跳转，Escape 清空",
                    "Use ↑ ↓ to choose, Enter to jump, Escape to clear",
                )),
        );
        if hits.is_empty() {
            results = results.child(
                div()
                    .py_8()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.t("没有匹配的结果", "No matching results"))
                    .child(
                        div()
                            .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                            .text_size(theme::text_size(14.))
                            .child(self.t(
                                "试试“壁纸”“字体”或“快捷键”",
                                "Try wallpaper, font or shortcuts",
                            )),
                    )
                    .map(|view| crate::ui_test::probe("settings-search-empty", view)),
            );
        }
        for (index, hit) in hits.into_iter().enumerate() {
            let label = hit.label(&self.assets.materials);
            let selected = index == self.settings_search.selected;
            let (_, zh, en) = super::SECTIONS[hit.group.section];
            let path = if hit.group.reveal == Reveal::Guide {
                self.t(zh, en)
            } else {
                format!(
                    "{} › {}",
                    self.t(zh, en),
                    self.t(hit.group.zh, hit.group.en)
                )
            };
            let scroll = self.settings_search.scroll.clone();
            let reveal_selected = self.settings_search.reveal_selected.clone();
            results = results.child(
                MaterialButton::new(("settings-search-result", index))
                    .variant(if selected {
                        ButtonVariant::Tonal
                    } else {
                        ButtonVariant::Text
                    })
                    .w_full()
                    .min_w_0()
                    .h_auto()
                    .min_h(px(64.))
                    .px_4()
                    .py_3()
                    .rounded(px(14.))
                    .justify_start()
                    .gap_3()
                    .accessibility_label(format!("{label} · {path}"))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(theme::text_size(15.))
                                    .font_weight(theme::font_weight(FontWeight::MEDIUM))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .text_size(theme::text_size(13.))
                                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                                    .child(path),
                            ),
                    )
                    .child(icon("arrow_forward").size(px(20.)))
                    .on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.jump_to_setting(hit, window, cx)
                        }),
                    )
                    .map(|button| {
                        crate::ui_test::probe(format!("settings-search-hit-{}", hit.key), button)
                    })
                    .map(|button| {
                        div()
                            .relative()
                            .child(button)
                            .on_prepaint(move |bounds, window, _| {
                                if selected && reveal_selected.replace(false) {
                                    let viewport = scroll.bounds();
                                    let delta = if bounds.top() < viewport.top() {
                                        viewport.top() - bounds.top()
                                    } else if bounds.bottom() > viewport.bottom() {
                                        viewport.bottom() - bounds.bottom()
                                    } else {
                                        px(0.)
                                    };
                                    if delta != px(0.) {
                                        scroll.set_offset(point(
                                            px(0.),
                                            (scroll.offset().y + delta).min(px(0.)),
                                        ));
                                        window.refresh();
                                    }
                                }
                            })
                    }),
            );
        }
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(theme::text_size(28.))
                    .font_weight(theme::font_weight(FontWeight::MEDIUM))
                    .child(
                        self.t("找到 {count} 项结果", "{count} results")
                            .replace("{count}", &count.to_string()),
                    ),
            )
            .child(results)
            .map(|results| crate::ui_test::probe("settings-search-results", results))
    }
}
