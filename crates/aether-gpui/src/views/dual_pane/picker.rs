//! 工具栏主按钮仍可快速收合。箭头选择布局，图标和文件区共用同一份分割规则。
use super::*;
use crate::{state::Page, ui_test::probe};
use aether_core::{
    settings::worksets,
    skin_plugins::{MainSide, Shell},
};
use gpui_kit::component::{Selectable, popover::Popover};
use std::{rc::Rc, time::Duration};

pub(in crate::views) fn label(layout: PaneLayout) -> String {
    use PaneLayout::*;
    let (zh, en) = match layout {
        Single => ("单窗格", "Single pane"),
        SideBySide => ("左右双栏", "Side by side"),
        Stacked => ("上下双栏", "Stacked panes"),
        Grid => ("四宫格", "Four-pane grid"),
        LeftMain => ("左一右二", "One left, two right"),
        RightMain => ("左二右一", "Two left, one right"),
        TopMain => ("上一下二", "One above, two below"),
        BottomMain => ("上二下一", "Two above, one below"),
        ThreeRows => ("三行", "Three rows"),
        ThreeColumns => ("三列", "Three columns"),
        FourColumns => ("四列", "Four columns"),
        FourRows => ("四行", "Four rows"),
    };
    crate::i18n::text(zh, en)
}

fn active_cell(layout: PaneLayout, native_workset: bool, slot: usize) -> Option<usize> {
    match layout {
        PaneLayout::Single => None,
        // 右主栏的主、参考、交付在图标上的顺序与原生工作集的逻辑栏号不同。
        PaneLayout::RightMain if native_workset => Some([2, 0, 1][slot]),
        _ => Some(slot),
    }
}

fn glyph(layout: PaneLayout, side: f32, ink: Rgba, active: Option<usize>) -> Div {
    let stroke = px(if side > 20. { 1.6 } else { 1.35 });
    let bands = layout.bands();
    let rows = matches!(bands, Bands::Rows(_));
    let cell = || div().flex().flex_1().min_w_0().min_h_0().border_color(ink);
    div()
        .size(px(side))
        .flex_shrink_0()
        .flex()
        .when(rows, |d| d.flex_col())
        .border(stroke)
        .border_color(ink)
        .rounded(px(2.))
        .children(bands.sizes().iter().enumerate().map(|(i, &count)| {
            let start = bands.sizes()[..i].iter().sum::<usize>();
            cell()
                .when(!rows, |d| d.flex_col())
                .when(i > 0 && rows, |d| d.border_t(stroke))
                .when(i > 0 && !rows, |d| d.border_l(stroke))
                .children((0..count).map(|j| {
                    cell()
                        .when(active == Some(start + j), |d| d.bg(ink.opacity(0.78)))
                        .when(j > 0 && rows, |d| d.border_l(stroke))
                        .when(j > 0 && !rows, |d| d.border_t(stroke))
                }))
        }))
}

// 选中时继承按钮实际前景，兼容 Tonal、透明材质和声明式工具栏。
#[derive(gpui_kit::IntoElement)]
struct LayoutGlyph {
    layout: PaneLayout,
    active: Option<usize>,
}

impl RenderOnce for LayoutGlyph {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let ink = if self.layout == PaneLayout::Single {
            theme::tokens().icon
        } else {
            window.text_style().color.into()
        };
        glyph(self.layout, 17., ink, self.active)
    }
}

struct RecentWorkset {
    row: worksets::Workset,
    layout: PaneLayout,
    open: bool,
}

impl RecentWorkset {
    fn button(&self, i: usize) -> MaterialButton {
        let t = theme::tokens();
        let number = (i + 1).to_string();
        let status = if self.open {
            crate::i18n::text("已打开", "Open")
        } else {
            crate::i18n::text("在新标签中打开", "Open in new tab")
        };
        MaterialButton::new(("layout-recent", i))
            .variant(ButtonVariant::Text)
            .button_size(ButtonSize::Small)
            .w_full()
            .accessibility_label(format!(
                "{number} · {} · {} · {status}",
                self.row.name,
                label(self.layout)
            ))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(glyph(self.layout, 15., t.text, None))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(t.text)
                            .child(self.row.name.clone()),
                    )
                    .when(self.open, |d| {
                        d.child(div().flex_none().text_size(px(12.)).child(status))
                    })
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(12.))
                            .text_color(t.text.opacity(0.72))
                            .child(number),
                    ),
            )
    }
}

#[derive(gpui_kit::IntoElement)]
struct LayoutTrigger {
    current: PaneLayout,
    active: Option<usize>,
    name: String,
    standalone: bool,
    open: bool,
}
impl Selectable for LayoutTrigger {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }
    fn is_selected(&self) -> bool {
        self.open
    }
}
impl RenderOnce for LayoutTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ink = theme::tokens().icon;
        let name = self.name;
        let trigger = div()
            .id("pane-layout-trigger")
            .flex()
            .items_center()
            .justify_center()
            .role(accesskit::Role::Button)
            .aria_label(name.clone())
            .focusable()
            .tab_stop(true)
            .w(px(if self.standalone { 46. } else { 24. }))
            .h(theme::text_size(32.))
            .gap(px(3.))
            .rounded(px(9.))
            .cursor_pointer()
            .when(self.open, |d| d.bg(ink.opacity(0.12)))
            .hover(|d| d.bg(ink.opacity(0.08)))
            .focus_visible(|d| d.bg(ink.opacity(0.15)))
            .when(self.standalone, |d| {
                d.child(glyph(self.current, 17., ink, self.active))
            })
            .child(icon("expand_more").size(px(18.)).color(ink));
        MaterialTooltip::plain("pane-layout-tip", name)
            .show_delay(Duration::from_millis(450))
            .hide_delay(Duration::ZERO)
            .trigger(probe("pane-layout-trigger", trigger))
    }
}

impl Explorer {
    // 工作集可由皮肤声明主目录在右。其原生三栏对应屏幕上的右主栏图标。
    pub(super) fn orient_layout(&self, layout: PaneLayout) -> PaneLayout {
        if self.shell() == Shell::Workset
            && self.appearance.skin.layout.main_side == Some(MainSide::Right)
        {
            match layout {
                PaneLayout::LeftMain => PaneLayout::RightMain,
                PaneLayout::RightMain => PaneLayout::LeftMain,
                _ => layout,
            }
        } else {
            layout
        }
    }

    fn active_layout_cell(&self, layout: PaneLayout) -> Option<usize> {
        active_cell(layout, self.native_workset_layout(), self.active_slot()?)
    }

    pub(in crate::views) fn layout_glyph(&self) -> impl IntoElement + use<> {
        let layout = self.orient_layout(self.tab().layout.current());
        LayoutGlyph {
            layout,
            active: self.active_layout_cell(layout),
        }
    }

    pub(in crate::views) fn apply_pane_layout(
        &mut self,
        layout: PaneLayout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dialog.is_some()
            || self.page != Page::Files
            || self.plugin_workbench.showing_directory_table()
        {
            return;
        }
        let layout = self.orient_layout(layout);
        let shell = self.shell();
        for pane in self.tab_mut().select_layout(shell, layout) {
            self.load_pane(pane, cx);
        }
        self.pointer.marquee = None;
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub(in crate::views) fn layout_picker(
        &self,
        standalone: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        const COLUMNS: usize = 4;
        let current = self.orient_layout(self.tab().layout.current());
        let cell = self.active_layout_cell(current);
        let mut name = format!("{} · {}", self.t("窗格布局", "Pane layout"), label(current));
        if current != PaneLayout::Single
            && let Some(slot) = self.active_slot()
        {
            name.push_str(&format!(
                " · {} {}",
                self.t("当前", "Active"),
                self.pane_label(slot)
            ));
        }
        let owner = cx.entity().downgrade();
        let handles = window
            .use_keyed_state("pane-layout-focus", cx, |_, cx| {
                PaneLayout::ALL.map(|_| cx.focus_handle())
            })
            .read(cx)
            .clone();
        let selected = PaneLayout::ALL
            .iter()
            .position(|&layout| layout == current)
            .unwrap();
        let tokens = theme::tokens();
        let accent = if self.dark {
            rgb(0x4caaff)
        } else {
            rgb(0x0072e5)
        };
        Popover::new("pane-layout-popover")
            .appearance(false)
            .anchor(Anchor::TopCenter)
            .arrow(true)
            .offset(px(5.))
            .track_focus(&handles[selected])
            .trigger(LayoutTrigger {
                current,
                active: cell,
                name,
                standalone,
                open: false,
            })
            .bg(tokens.panel.opacity(0.98))
            .rounded(px(18.))
            .border_1()
            .border_color(tokens.border)
            .shadow_lg()
            .content(move |_, _, cx| {
                let focus = handles.clone();
                let keyboard_owner = owner.clone();
                // 只在弹层实际渲染时解析快照；键盘和点击指向同一批记录。
                let recent = owner
                    .read_with(cx, |this, _| {
                        worksets::saved(&this.settings)
                            .into_iter()
                            .take(3)
                            .map(|row| {
                                Rc::new(RecentWorkset {
                                    open: this.open_workset_index(&row.name).is_some(),
                                    layout: this.orient_layout(row.layout),
                                    row,
                                })
                            })
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let shortcuts = recent.clone();
                let mut grid = div()
                    .id("pane-layout-grid")
                    .flex()
                    .flex_col()
                    .p(px(12.))
                    .gap(px(4.))
                    .on_key_down(cx.listener(move |state, event: &KeyDownEvent, window, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        if let Some(index) = ["1", "2", "3"]
                            .iter()
                            .position(|key| *key == event.keystroke.key)
                            && let Some(entry) = shortcuts.get(index)
                        {
                            cx.stop_propagation();
                            if !event.is_held {
                                state.dismiss(window, cx);
                                let _ = keyboard_owner.update(cx, |this, cx| {
                                    this.switch_workset(&entry.row, window, cx)
                                });
                            }
                            return;
                        }
                        let Some(i) = focus.iter().position(|h| h.is_focused(window)) else {
                            return;
                        };
                        let count = focus.len();
                        let next = match event.keystroke.key.as_str() {
                            "enter" | "space" => {
                                state.dismiss(window, cx);
                                let _ = keyboard_owner.update(cx, |this, cx| {
                                    this.apply_pane_layout(PaneLayout::ALL[i], window, cx)
                                });
                                cx.stop_propagation();
                                return;
                            }
                            "left" => (i + count - 1) % count,
                            "right" => (i + 1) % count,
                            "up" => (i + count - COLUMNS) % count,
                            "down" => (i + COLUMNS) % count,
                            "home" => 0,
                            "end" => count - 1,
                            _ => return,
                        };
                        focus[next].focus(window, cx);
                        cx.stop_propagation();
                    }));
                for (row, cells) in handles.chunks(COLUMNS).enumerate() {
                    let mut strip = div().flex().gap(px(6.));
                    for (column, handle) in cells.iter().enumerate() {
                        let i = row * COLUMNS + column;
                        let layout = PaneLayout::ALL[i];
                        let active = layout == current;
                        let owner = owner.clone();
                        let choose = cx.listener(move |state, _: &ClickEvent, window, cx| {
                            state.dismiss(window, cx);
                            let _ = owner
                                .update(cx, |this, cx| this.apply_pane_layout(layout, window, cx));
                        });
                        let item = gpui_kit::base::Radio::new(("pane-layout", i))
                            .accessibility_label(label(layout))
                            .set_position(i + 1, handles.len())
                            .checked(active)
                            .track_focus(handle)
                            .tab_stop(active)
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(46.))
                            .h(px(42.))
                            .rounded(px(9.))
                            .cursor_pointer()
                            .border_1()
                            .border_color(rgba(0))
                            .focus_visible(|d| d.border_color(accent))
                            .when(active, |d| d.bg(accent.opacity(0.10)))
                            .hover(|d| {
                                d.bg(if active {
                                    accent.opacity(0.16)
                                } else {
                                    tokens.text.opacity(0.08)
                                })
                            })
                            .child(glyph(
                                layout,
                                23.,
                                if active {
                                    accent
                                } else {
                                    tokens.text.opacity(0.78)
                                },
                                if active { cell } else { None },
                            ))
                            .on_click(choose);
                        strip = strip.child(
                            MaterialTooltip::plain(("pane-layout-tip", i), label(layout))
                                .placement(gpui_kit::base::Placement::Bottom)
                                .show_delay(Duration::from_millis(400))
                                .hide_delay(Duration::ZERO)
                                .trigger(probe(("pane-layout", i), item)),
                        );
                    }
                    grid = grid.child(strip);
                }
                if !recent.is_empty() {
                    let mut list = div()
                        .flex()
                        .flex_col()
                        .w(px(202.))
                        .gap(px(2.))
                        .child(div().h(px(1.)).my_1().bg(tokens.border))
                        .child(
                            div()
                                .px_2()
                                .text_size(px(12.))
                                .text_color(tokens.text.opacity(0.72))
                                .child(crate::i18n::text("最近保存的工作集", "Recently saved")),
                        );
                    for (i, entry) in recent.into_iter().enumerate() {
                        let owner = owner.clone();
                        let button =
                            entry
                                .button(i)
                                .on_click(cx.listener(move |state, _, window, cx| {
                                    state.dismiss(window, cx);
                                    let _ = owner.update(cx, |this, cx| {
                                        this.switch_workset(&entry.row, window, cx)
                                    });
                                }));
                        list = list.child(probe(("layout-recent", i), button));
                    }
                    grid = grid.child(probe("layout-recent-worksets", list));
                }
                let manage = owner.clone();
                let library = MaterialButton::new("layout-worksets")
                    .variant(ButtonVariant::Text)
                    .button_size(ButtonSize::Small)
                    .child(icon("folder_open").size(px(16.)))
                    .child(crate::i18n::text(
                        "保存与打开工作集",
                        "Save or open worksets",
                    ))
                    .on_click(cx.listener(move |state, _, window, cx| {
                        state.dismiss(window, cx);
                        let _ = manage.update(cx, |this, cx| this.edit_workset(window, cx));
                    }));
                let new = owner.clone();
                let add = MaterialButton::new("layout-new-tab")
                    .variant(ButtonVariant::Text)
                    .button_size(ButtonSize::Small)
                    .child(icon("add").size(px(16.)))
                    .child(crate::i18n::text("在此栏新建标签", "New tab in this pane"))
                    .on_click(cx.listener(move |state, _, window, cx| {
                        state.dismiss(window, cx);
                        let _ = new.update(cx, |this, cx| {
                            let slot = this.active_slot().unwrap_or(0);
                            this.new_pane_tab(slot, window, cx);
                        });
                    }));
                probe(
                    "pane-layout-grid",
                    grid.child(div().h(px(1.)).my_1().bg(tokens.border))
                        .child(probe("layout-new-tab", add))
                        .child(probe("layout-worksets", library)),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{PaneLayout, active_cell};

    #[test]
    fn active_cell_follows_screen_order_except_the_native_mirrored_workset() {
        use PaneLayout::*;
        for layout in PaneLayout::ALL {
            for slot in 0..layout.count() {
                assert_eq!(
                    active_cell(layout, false, slot),
                    (layout != Single).then_some(slot)
                );
            }
        }
        assert_eq!(
            [0, 1, 2].map(|slot| active_cell(RightMain, true, slot)),
            [Some(2), Some(0), Some(1)]
        );
    }
}
