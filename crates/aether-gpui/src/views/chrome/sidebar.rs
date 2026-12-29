//! Sidebar presentation and its async projection of the canonical Store tags.
mod catalog;
mod categories;
mod model;
mod projection;
mod storage;
mod tags;
mod tree;
use model::{HEADER_HEIGHT, ITEM_GAP, ROW_HEIGHT, SECTION_GAP, SectionLayout};
pub(crate) use model::{TAG_COLORS, TagColor};

use crate::{
    app::{Dialog, Explorer},
    state::Page,
    theme,
    views::{
        expressive, icon,
        scrollbars::{self, GUTTER},
    },
};
use aether_core::plugins::sidebar::Section;
use aether_core::{CollectionId, Location, TagId};
use gpui_kit::{base::Scrollbar, prelude::*, *};
use gpui_kit_material::{
    motion::{self, MotionToken},
    prelude::*,
};
pub(crate) use projection::CatalogItem;
pub(crate) use projection::section_labels;

pub struct SidebarState {
    tree: tree::NavigationTree,
    tree_scroll: UniformListScrollHandle,
    scroll: ScrollHandle,
    collapsed: [bool; 6],
    category_expanded: [bool; 5],
    all_tags_open: bool,
    tags: Vec<String>,
    assignments: std::collections::HashMap<Location, Vec<String>>,
    favorites: std::collections::HashSet<Location>,
    tags_updating: bool,
    tags_loading: bool,
    tags_error: Option<String>,
    tags_generation: u64,
}

impl SidebarState {
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn projection_pending_for_test(&self) -> bool {
        self.tags_loading
    }

    pub(crate) fn is_favorite(&self, location: &Location) -> bool {
        self.favorites.contains(location)
    }

    pub(crate) fn tags_for(&self, location: &Location) -> &[String] {
        self.assignments
            .get(location)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub(crate) fn custom_tags(&self) -> Vec<String> {
        model::custom_tags(&self.tags)
    }
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            tree: Default::default(),
            tree_scroll: UniformListScrollHandle::new(),
            scroll: ScrollHandle::new(),
            collapsed: [false, true, true, true, false, false],
            category_expanded: [false; 5],
            all_tags_open: false,
            tags: Vec::new(),
            assignments: Default::default(),
            favorites: Default::default(),
            tags_updating: false,
            tags_loading: false,
            tags_error: None,
            tags_generation: 0,
        }
    }
}

#[cfg(test)]
mod defaults_tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn secondary_sections_start_collapsed() {
        assert_eq!(
            SidebarState::default().collapsed,
            [false, true, true, true, false, false]
        );
    }

    #[::core::prelude::v1::test]
    fn tags_for_reads_only_the_requested_location() {
        let mut sidebar = SidebarState::default();
        let tagged = Location::Local("/tagged".into());
        sidebar
            .assignments
            .insert(tagged.clone(), vec!["tag-red".into()]);
        assert_eq!(sidebar.tags_for(&tagged), &["tag-red"]);
        assert!(
            sidebar
                .tags_for(&Location::Local("/other".into()))
                .is_empty()
        );
    }
}

#[derive(Clone)]
enum Destination {
    Home,
    Location(Location),
    Category(crate::state::categories::Filter),
    Storage,
    ExternalVolumes,
    History,
    Remote,
    #[cfg(windows)]
    RecycleBin,
    AllTags,
}

enum Mark {
    Icon(&'static str),
    Color(&'static TagColor),
    Tag,
    AllTags,
}

struct SidebarRow {
    id: ElementId,
    key: String,
    label: String,
    mark: Mark,
    destination: Destination,
}
impl SidebarRow {
    fn place(
        id: impl Into<ElementId>,
        key: &str,
        symbol: &'static str,
        label: String,
        location: Location,
    ) -> Self {
        Self {
            id: id.into(),
            key: key.to_owned(),
            label,
            mark: Mark::Icon(symbol),
            destination: Destination::Location(location),
        }
    }
    fn action(
        id: &'static str,
        symbol: &'static str,
        label: String,
        destination: Destination,
    ) -> Self {
        Self {
            id: id.into(),
            key: id.to_owned(),
            label,
            mark: Mark::Icon(symbol),
            destination,
        }
    }
    fn selected(&self, explorer: &Explorer) -> bool {
        match &self.destination {
            Destination::Home => explorer.page == Page::Home,
            Destination::Location(location) => {
                explorer.page == Page::Files
                    && explorer.tab().pane().category_filter.is_none()
                    && &explorer.tab().pane().location == location
            }
            Destination::Category(filter) => {
                explorer.page == Page::Files
                    && explorer.tab().pane().category_filter == Some(*filter)
            }
            Destination::Storage => explorer.page == Page::Storage,
            Destination::ExternalVolumes => explorer.page == Page::ExternalVolumes,
            Destination::History => explorer.page == Page::History,
            Destination::AllTags => {
                explorer.page == Page::Files
                    && explorer.tab().pane().category_filter.is_none()
                    && !explorer.sidebar.all_tags_open
                    && matches!(&explorer.tab().pane().location, Location::Collection(CollectionId::Tag(tag))
                    if !TAG_COLORS.iter().any(|color| color.id == tag.0))
            }
            _ => false,
        }
    }
}
struct SidebarGroup {
    section: Section,
    rows: Vec<SidebarRow>,
}

/// One spatial channel moves the same tonal indicator between destinations.
/// GPUI Base retargets from its current presentation and finishes under Reduce Motion.
#[derive(gpui_kit::IntoElement)]
struct SelectionPill {
    top: f32,
    ink: Rgba,
}
impl RenderOnce for SelectionPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let top = motion::token_value(
            "sidebar-selection-position",
            self.top,
            MotionToken::DefaultSpatial,
            window,
            cx,
        );
        #[cfg(all(feature = "visual-test", target_os = "macos"))]
        crate::ui_test::SIDEBAR_MOTION.with(|samples| samples.borrow_mut().push((top, self.top)));
        div()
            .absolute()
            .left(px(4.))
            .right(px(4.))
            .top(px(top))
            .h(px(ROW_HEIGHT))
            .rounded(px(14.))
            .bg(self.ink.opacity(0.08))
    }
}

impl Explorer {
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn sidebar_scroll_for_test(&self) -> ScrollHandle {
        self.sidebar.scroll.clone()
    }

    fn activate_sidebar(
        &mut self,
        destination: &Destination,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match destination {
            Destination::Home => self.show_home(window, cx),
            Destination::Location(location) => self.navigate(location.clone(), window, cx),
            Destination::Category(filter) => self.toggle_category_filter(Some(*filter), window, cx),
            Destination::Storage | Destination::ExternalVolumes => {
                self.page = if matches!(destination, Destination::ExternalVolumes) {
                    Page::ExternalVolumes
                } else {
                    Page::Storage
                };
                self.workspace_focus.focus(window, cx);
                self.refresh_storage(cx);
            }
            Destination::History => {
                self.page = Page::History;
                self.workspace_focus.focus(window, cx);
                self.refresh_history(cx);
            }
            Destination::Remote => self.show_dialog(Dialog::Remote, window, cx),
            #[cfg(windows)]
            Destination::RecycleBin => self.job(
                || {
                    aether_platform::workspace::open_recycle_bin()
                        .map_err(crate::i18n::UiError::from)
                },
                |this, result, _| {
                    if let Err(error) = result {
                        this.error = Some(error);
                    }
                },
                cx,
            ),
            Destination::AllTags => {
                self.sidebar.all_tags_open = !self.sidebar.all_tags_open;
                if self.sidebar.all_tags_open {
                    self.refresh_sidebar_tags(cx);
                }
            }
        }
        cx.notify();
    }

    fn sidebar_item(
        &self,
        row: SidebarRow,
        shared_pill: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Destination::Category(filter) = &row.destination {
            return self.category_sidebar_item(*filter, cx);
        }
        let selected = row.selected(self);
        let id = row.id.clone();
        let label = row.label.clone();
        let foreground = self.navigation_tokens().text;
        let mark = match row.mark {
            Mark::Icon(symbol) if self.navigation_colors().is_some() => div()
                .size(px(28.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(icon(symbol).size(px(18.)).color(foreground))
                .into_any_element(),
            Mark::Icon(symbol) => expressive::nav_mark(
                row.id.clone(),
                symbol,
                selected,
                match symbol {
                    "auto_awesome" | "restore" => ColorRole::TERTIARY,
                    "pie_chart" => ColorRole::SECONDARY,
                    _ => ColorRole::PRIMARY,
                },
            )
            .into_any_element(),
            Mark::Color(tag) => div()
                .size(px(28.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(12.))
                        .rounded_full()
                        .bg(rgb(tag.rgb))
                        .border_1()
                        .border_color(rgb(tag.rgb).opacity(0.65)),
                )
                .into_any_element(),
            Mark::Tag => div()
                .size(px(28.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    icon("label")
                        .size(px(18.))
                        .color(color(ColorRole::TERTIARY)),
                )
                .into_any_element(),
            Mark::AllTags => div()
                .size(px(28.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(12.))
                        .rounded_full()
                        .border_2()
                        .border_color(self.navigation_tokens().secondary),
                )
                .into_any_element(),
        };
        let all_tags = matches!(&row.destination, Destination::AllTags);
        MaterialButton::new(row.id)
            .variant(ButtonVariant::Text)
            // Medium avoids the compact button's expanded 48dp hit target;
            // these are actual dense 36dp desktop navigation rows.
            .button_size(ButtonSize::Medium)
            .shape(ButtonShape::Square)
            .accessibility_label(label.clone())
            .aria_selected(selected)
            .when(all_tags, |button| {
                button.aria_expanded(self.sidebar.all_tags_open)
            })
            .w_full()
            .h(px(ROW_HEIGHT))
            .min_h(px(ROW_HEIGHT))
            .px_2()
            .rounded(px(14.))
            .bg(if selected && !shared_pill {
                foreground.opacity(0.08)
            } else {
                rgba(0)
            })
            .text_color(foreground)
            .hover(move |style| {
                style.bg(foreground.opacity(if selected && !shared_pill { 0.12 } else { 0.04 }))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.press_directory_click()),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if let Destination::Location(
                    location @ (Location::Local(_) | Location::Remote { .. }),
                ) = &row.destination
                    && this.click_directory(location.clone(), event, window, cx)
                {
                    return;
                }
                this.activate_sidebar(&row.destination, window, cx)
            }))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(mark)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(theme::text_size(13.))
                            .font_weight(theme::font_weight(if selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            }))
                            .text_color(foreground)
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(label),
                    )
                    .when(all_tags, |view| {
                        view.child(
                            icon(if self.sidebar.all_tags_open {
                                "expand_more"
                            } else {
                                "chevron_right"
                            })
                            .size(px(14.))
                            .color(self.navigation_tokens().secondary),
                        )
                    }),
            )
            .map(|element| crate::ui_test::probe(id.clone(), element))
            .map(|element| {
                if shared_pill {
                    RevealFocus::new((id, "reveal"), element, self.sidebar.scroll.clone())
                        .into_any_element()
                } else {
                    element
                }
            })
            .into_any_element()
    }

    fn sidebar_heading(
        &self,
        section: usize,
        group: &SidebarGroup,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let expanded = !self.sidebar.collapsed[section];
        let tokens = self.navigation_tokens();
        let (zh, en) = section_labels(group.section);
        let label = self.t(zh, en);
        MaterialButton::new(("sidebar-section", section))
            .variant(ButtonVariant::Text)
            .button_size(ButtonSize::Medium)
            .shape(ButtonShape::Square)
            .accessibility_label(label.clone())
            .aria_expanded(expanded)
            .h(px(HEADER_HEIGHT))
            .min_h(px(HEADER_HEIGHT))
            .w_full()
            .px_3()
            .rounded(px(10.))
            .bg(rgba(0))
            .text_color(self.navigation_tokens().secondary)
            .hover(move |style| style.bg(tokens.text.opacity(0.04)).text_color(tokens.text))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.sidebar.collapsed[section] = !this.sidebar.collapsed[section];
                cx.notify();
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "left" => this.sidebar.collapsed[section] = true,
                    "right" => this.sidebar.collapsed[section] = false,
                    _ => return,
                }
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(theme::text_size(12.))
                            .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                            .child(label),
                    )
                    .child(
                        icon(if expanded {
                            "expand_more"
                        } else {
                            "chevron_right"
                        })
                        .size(px(14.))
                        .color(self.navigation_tokens().secondary),
                    ),
            )
            .map(|element| crate::ui_test::probe(("sidebar-section", section), element))
            .map(|element| {
                RevealFocus::new(
                    ("sidebar-section-reveal", section),
                    element,
                    self.sidebar.scroll.clone(),
                )
            })
            .into_any_element()
    }

    pub fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let groups = self.sidebar_groups();
        let show_tag_status = self.sidebar.all_tags_open
            && (self.sidebar.tags_loading
                || self.sidebar.tags_error.is_some()
                || model::custom_tags(&self.sidebar.tags).is_empty());
        let layout = groups
            .iter()
            .map(|group| SectionLayout {
                expanded: !self.sidebar.collapsed[group.section as usize],
                rows: group.rows.len()
                    + usize::from(group.section == Section::Tags && show_tag_status),
            })
            .collect::<Vec<_>>();
        let selected_top = groups.iter().enumerate().find_map(|(section, group)| {
            group
                .rows
                .iter()
                .position(|row| row.selected(self))
                .and_then(|row| model::selection_top(&layout, section, row))
        });
        let mut locations = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(SECTION_GAP))
            .flex_shrink_0()
            .when_some(selected_top, |view, top| {
                view.child(SelectionPill {
                    top,
                    ink: self.navigation_tokens().text,
                })
            });
        for group in groups {
            let section = group.section as usize;
            let heading = self.sidebar_heading(section, &group, cx);
            let mut content = div()
                .relative()
                .flex()
                .flex_col()
                .flex_shrink_0()
                .gap(px(ITEM_GAP))
                .child(heading);
            if !self.sidebar.collapsed[section] {
                content = content.children(
                    group
                        .rows
                        .into_iter()
                        .map(|row| div().mx_1().child(self.sidebar_item(row, true, cx))),
                );
                if section == 3 && show_tag_status {
                    let message = if self.sidebar.tags_loading {
                        self.t("正在读取标签…", "Loading tags…")
                    } else if self.sidebar.tags_error.is_some() {
                        self.t(
                            "标签读取失败，请重新展开重试",
                            "Could not load tags. Reopen to retry.",
                        )
                    } else {
                        self.t("暂无自定义标签", "No custom tags yet")
                    };
                    content = content.child(
                        div()
                            .h(px(ROW_HEIGHT))
                            .px_3()
                            .flex()
                            .items_center()
                            .text_size(px(11.))
                            .text_color(self.navigation_tokens().secondary)
                            .child(message),
                    );
                }
            }
            locations = locations.child(content);
        }
        div()
            .id("sidebar")
            .role(accesskit::Role::Navigation)
            .aria_label(self.t("侧边栏", "Sidebar"))
            .relative()
            .on_key_down(|event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "up" => window.focus_prev(cx),
                    "down" => window.focus_next(cx),
                    _ => return,
                }
                cx.stop_propagation();
            })
            .w(px(self.geometry().sidebar_width.into()))
            .when(
                self.stacked_nav() || self.appearance.banner.is_some(),
                |d| d.h_full().min_h_0(),
            )
            .flex_shrink_0()
            .flex()
            .flex_col()
            .py_2()
            .gap_2()
            .when_some(self.navigation_colors(), |d, colors| {
                d.bg(colors.background).text_color(colors.ink)
            })
            .when(self.wallpaper_glass_mode(), |d| {
                d.child(self.glass_probe(crate::views::glass::integration::Slot::Sidebar, 0))
            })
            .child(
                MaterialButton::new("settings")
                    .variant(ButtonVariant::Tonal)
                    .tone(ButtonTone::Neutral)
                    .button_size(ButtonSize::Small)
                    .shape(ButtonShape::Round)
                    .icon(icon("tune"))
                    .child(self.t("设置", "Settings"))
                    .accessibility_label(self.t("设置", "Settings"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.page = Page::Settings;
                        this.workspace_focus.focus(window, cx);
                        cx.notify();
                    }))
                    .map(|element| crate::ui_test::probe("settings", element)),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("sidebar-locations")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.sidebar.scroll)
                            .pr(px(GUTTER))
                            .child(locations),
                    )
                    .child(scrollbars::on_hover(
                        Scrollbar::vertical(&self.sidebar.scroll).id("sidebar-scrollbar"),
                        "sidebar-locations-scroll-area",
                    )),
            )
            .child(self.render_sidebar_storage(cx))
            .into_any_element()
    }
}
