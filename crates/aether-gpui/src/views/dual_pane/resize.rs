//! 各皮肤共用同一根分隔线。按下时冻结几何，移动只预览，松手才改当前标签。
use super::*;
use crate::state::pane_layout::{Dividers, Run};
use aether_core::skin_plugins::Shell;

#[derive(Clone, Copy)]
pub(in crate::views) struct PaneResize {
    tab: u64,
    shell: Shell,
    layout: PaneLayout,
    run: Run,
    cut: usize,
    horizontal: bool,
    reversed: bool,
    start: Point<Pixels>,
    span: f32,
    initial: Dividers,
    preview: Dividers,
}

fn minimum(span: f32, horizontal: bool, count: usize) -> u16 {
    let extent = if horizontal { 144. } else { 100. };
    (10000. * extent / span.max(1.))
        .clamp(500., 10000. / count as f32)
        .floor() as u16
}

// 当窗口变窄时临时约束可见尺寸，不把挤压后的比例写回工作集。
fn fit(run: Run, mut dividers: Dividers, min: u16) -> Dividers {
    for i in 1..run.count {
        let start = run.edge(dividers, i - 1) + min;
        let end = 10000 - (run.count - i) as u16 * min;
        dividers.0[run.offset + i - 1] = run.edge(dividers, i).clamp(start, end);
    }
    dividers
}

impl PaneResize {
    fn matches(&self, owner: &Explorer) -> bool {
        self.tab == owner.tab().id
            && self.shell == owner.shell()
            && self.layout == owner.tab().layout.current()
    }
    fn moved(&mut self, position: Point<Pixels>) {
        let delta = if self.horizontal {
            position.x - self.start.x
        } else {
            position.y - self.start.y
        };
        let fraction =
            f32::from(delta) / self.span.max(1.) * if self.reversed { -10000. } else { 10000. };
        let min = minimum(self.span, self.horizontal, self.run.count);
        let limits = fit(self.run, self.initial, min);
        let index = self.run.offset + self.cut - 1;
        let start = self.run.edge(limits, self.cut - 1) + min;
        let end = self.run.edge(limits, self.cut + 1) - min;
        self.preview = limits;
        self.preview.0[index] =
            ((f32::from(limits.0[index]) + fraction).round() as u16).clamp(start, end);
    }
}

impl Explorer {
    pub(in crate::views) fn update_pane_resize(
        &mut self,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut drag) = self.assets.pane_resize.take() else {
            return false;
        };
        if event.pressed_button == Some(MouseButton::Left) && drag.matches(self) {
            drag.moved(event.position);
            self.assets.pane_resize = Some(drag);
        }
        cx.notify();
        true
    }
    pub(in crate::views) fn finish_pane_resize(&mut self, cx: &mut Context<Self>) {
        if let Some(drag) = self.assets.pane_resize.take() {
            if drag.matches(self) {
                self.tab_mut().layout.set_dividers(drag.preview);
            }
            cx.notify();
        }
    }

    fn pane_divider(&self, drag: PaneResize, gap: Pixels, cx: &Context<Self>) -> AnyElement {
        let id = ("pane-divider", drag.run.offset + drag.cut - 1);
        let active = self
            .assets
            .pane_resize
            .is_some_and(|r| r.matches(self) && r.run == drag.run && r.cut == drag.cut);
        let accent = color(ColorRole::PRIMARY);
        let handle = div()
            .id(id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .role(accesskit::Role::Splitter)
            .aria_label(self.t(
                "拖动调整窗格，双击均分",
                "Drag to resize panes, double-click to equalize",
            ))
            .when(drag.horizontal, |d| d.w(gap).h_full().cursor_col_resize())
            .when(!drag.horizontal, |d| {
                d.h(gap).w_full().cursor(CursorStyle::ResizeUpDown)
            })
            .rounded(px(4.))
            .hover(|d| d.bg(accent.opacity(0.16)))
            .when(active, |d| d.bg(accent.opacity(0.26)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    if !drag.matches(this) {
                        return;
                    }
                    this.pointer.marquee = None;
                    this.focus.focus(window, cx);
                    if event.click_count == 2 {
                        let mut reset = drag.initial;
                        drag.run.reset(&mut reset);
                        this.tab_mut().layout.set_dividers(reset);
                        this.assets.pane_resize = None;
                    } else {
                        this.assets.pane_resize = Some(PaneResize {
                            start: event.position,
                            ..drag
                        });
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(
                div()
                    .rounded_full()
                    .bg(if active {
                        accent
                    } else {
                        self.scene_tokens().secondary.opacity(0.35)
                    })
                    .when(drag.horizontal, |d| d.w(px(2.)).h(px(24.)))
                    .when(!drag.horizontal, |d| d.h(px(2.)).w(px(24.))),
            );
        crate::ui_test::probe(id, handle)
    }

    pub(super) fn pane_strip(
        &self,
        run: Run,
        horizontal: bool,
        gap: Pixels,
        cells: Vec<AnyElement>,
        cx: &Context<Self>,
    ) -> AnyElement {
        debug_assert_eq!(cells.len(), run.count);
        let layout = self.tab().layout.current();
        let transfer = self.shell() == Shell::Transfer && layout == PaneLayout::SideBySide;
        let reversed =
            self.native_workset_layout() && horizontal && self.orient_layout(layout) != layout;
        let viewport = self.pointer.viewport.borrow().size;
        let length = if horizontal {
            viewport.width
        } else {
            viewport.height
        };
        let span = (f32::from(length - gap * (run.count + 1) as f32)
            - if transfer { 68. + f32::from(gap) } else { 0. })
        .max(1.);
        let initial = self.tab().layout.dividers();
        let preview = self
            .assets
            .pane_resize
            .filter(|d| d.matches(self))
            .map_or(initial, |d| d.preview);
        let limits = fit(run, preview, minimum(span, horizontal, run.count));
        let mut strip = div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .when(!horizontal, |d| d.flex_col());
        let mut ordered = cells;
        if reversed {
            ordered.reverse();
        }
        for (position, cell) in ordered.into_iter().enumerate() {
            let i = if reversed {
                run.count - 1 - position
            } else {
                position
            };
            if position > 0 {
                let drag = PaneResize {
                    tab: self.tab().id,
                    shell: self.shell(),
                    layout,
                    run,
                    cut: position,
                    horizontal,
                    reversed,
                    start: Point::default(),
                    span,
                    initial,
                    preview,
                };
                strip = strip.child(self.pane_divider(drag, gap, cx));
                if transfer {
                    strip = strip
                        .child(self.transfer_axis(cx))
                        .child(div().flex_none().w(gap));
                }
            }
            let width = run.edge(limits, i + 1) - run.edge(limits, i);
            strip = strip.child(
                div()
                    .flex()
                    .flex_basis(px(0.))
                    .flex_grow(f32::from(width))
                    .min_w_0()
                    .min_h_0()
                    .child(cell),
            );
        }
        strip.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn resizing_only_moves_its_own_edge_and_preserves_other_bands() {
        let mut drag = PaneResize {
            tab: 1,
            shell: Shell::Classic,
            layout: PaneLayout::Grid,
            run: PaneLayout::Grid.bands().inner(1),
            cut: 1,
            horizontal: true,
            reversed: false,
            start: Point::default(),
            span: 1000.,
            initial: Dividers([4400, 6800, 5000]),
            preview: Dividers::default(),
        };
        drag.moved(point(px(100.), px(20.)));
        assert_eq!(drag.preview.0, [4400, 6800, 6000]);
        drag.reversed = true;
        drag.moved(point(px(900.), px(0.)));
        assert_eq!(drag.preview.0, [4400, 6800, 1440]);
        drag.run.reset(&mut drag.preview);
        assert_eq!(drag.preview, drag.initial);
        let run = PaneLayout::FourColumns.bands().inner(0);
        assert_eq!(
            fit(run, Dividers([500, 1200, 9000]), minimum(360., true, 4)),
            PaneLayout::FourColumns.equal()
        );
    }
}
