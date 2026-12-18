use super::*;
use gpui_kit::base::{Placement, Radio, RadioGroup};
use gpui_kit_material::motion::{self, MotionToken};
use std::time::Duration;

const VIEWS: [(ViewMode, &str, &str, &str); 3] = [
    (ViewMode::List, "view_list", "列表", "List"),
    (ViewMode::Grid, "grid_view", "网格", "Grid"),
    (ViewMode::Columns, "view_column", "分栏", "Columns"),
];
const ITEM_WIDTH: f32 = 36.;
const INSET: f32 = 4.;
pub(super) const WIDTH: f32 = ITEM_WIDTH * VIEWS.len() as f32 + 2. * INSET;

impl Explorer {
    pub(super) fn render_view_switcher(
        &self,
        palette: Option<&ToolbarPalette>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mode = self.tab().mode();
        let selected = VIEWS
            .iter()
            .position(|view| view.0 == mode)
            .expect("directory view");
        let focus = window
            .use_keyed_state("view-focus", cx, |_, cx| VIEWS.map(|_| cx.focus_handle()))
            .read(cx)
            .clone();
        let stop = focus
            .iter()
            .position(|handle| handle.is_focused(window))
            .unwrap_or(selected);
        let width = theme::text_size(ITEM_WIDTH);
        let height = theme::text_size(32.);
        let inset = theme::text_size(INSET);
        #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
        let pilot = palette.is_some() && self.toolbar_backdrop("view-glass-pilot", window, cx);
        #[cfg(not(all(feature = "toolbar-glass", target_os = "macos")))]
        let pilot = false;
        // 只对索引做插值，字号变化时选区仍与实际命中区对齐。
        let position = motion::token_value(
            "view-selection-position",
            selected as f32,
            MotionToken::FastSpatial,
            window,
            cx,
        )
        .clamp(0., (VIEWS.len() - 1) as f32);
        let indicator = div()
            .absolute()
            .left(inset + width * position)
            .top(inset)
            .w(width)
            .h(height)
            .rounded_full()
            .map(|indicator| {
                if pilot {
                    indicator.bg(if gpui_kit_material::theme::is_dark() {
                        rgba(0xffffff24)
                    } else {
                        rgba(0xffffff52)
                    })
                } else if let Some(palette) = palette {
                    material::surface(indicator, &palette.selected)
                } else {
                    indicator.bg(color(ColorRole::PRIMARY))
                }
            });
        let mut group = RadioGroup::new("view-switcher")
            .axis(Axis::Horizontal)
            .aria_label(self.t("目录视图", "Directory view"))
            .relative()
            .flex()
            .flex_shrink_0()
            .w(theme::text_size(WIDTH))
            .items_center()
            .p(inset)
            .rounded_full()
            .map(|group| {
                if pilot {
                    group
                } else if let Some(palette) = palette {
                    material::surface(group, &palette.container)
                } else {
                    group.bg(theme::tokens().block)
                }
            });
        #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
        if pilot && let Some(palette) = palette {
            group = group.child(self.toolbar_backdrop_layer(
                "view-glass-pilot",
                &palette.container,
                window,
                cx,
            ));
        }
        group = group.child(crate::ui_test::probe("view-indicator", indicator));
        for (index, (mode, symbol, zh, en)) in VIEWS.into_iter().enumerate() {
            let label = self.t(zh, en);
            let ink = color(if index == position.round() as usize {
                if palette.is_some() || pilot {
                    ColorRole::PRIMARY
                } else {
                    ColorRole::ON_PRIMARY
                }
            } else {
                ColorRole::ON_SURFACE_VARIANT
            });
            let target = focus[index].clone();
            let select = cx.listener(move |this, _: &ClickEvent, window, cx| {
                target.focus(window, cx);
                this.set_view(mode, cx);
            });
            let radio = Radio::new(("view", index))
                .accessibility_label(label.clone())
                .set_position(index + 1, VIEWS.len())
                .checked(index == selected)
                .track_focus(&focus[index])
                .tab_stop(index == stop)
                .flex()
                .items_center()
                .justify_center()
                .w(width)
                .h(height)
                .cursor_pointer()
                .rounded_full()
                .border_2()
                .border_color(rgba(0))
                .focus_visible(|style| style.border_color(ink))
                .hover(|style| style.bg(ink.opacity(0.08)))
                .active(|style| style.bg(ink.opacity(0.12)))
                .child(icon(symbol).size(theme::text_size(20.)).color(ink))
                .on_change(move |_, event, window, cx| select(event, window, cx));
            group = group.child(
                MaterialTooltip::plain(("view-tooltip", index), label)
                    .placement(Placement::Bottom)
                    .show_delay(Duration::from_millis(150))
                    .hide_delay(Duration::ZERO)
                    .trigger(crate::ui_test::probe(("view", index), radio)),
            );
        }
        let group =
            group.on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let count = VIEWS.len();
                let next = match event.keystroke.key.as_str() {
                    "left" | "up" => (selected + count - 1) % count,
                    "right" | "down" => (selected + 1) % count,
                    "home" => 0,
                    "end" => count - 1,
                    _ => return,
                };
                cx.stop_propagation();
                focus[next].focus(window, cx);
                if next != selected {
                    this.set_view(VIEWS[next].0, cx);
                }
            }));
        crate::ui_test::probe("view-switcher", group)
    }
}
