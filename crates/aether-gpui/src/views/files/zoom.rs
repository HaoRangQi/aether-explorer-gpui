use super::*;
use crate::state::{Page, view_zoom};

impl Explorer {
    pub fn file_zoom_factor(&self) -> f32 {
        self.file_zoom_factor_for(self.tab().active_pane())
    }

    pub(in crate::views) fn file_zoom_factor_for(&self, pane: usize) -> f32 {
        let mode = self.tab().mode_for(pane);
        mode.zoom_factor(self.settings.number(mode.zoom_key()))
    }

    pub(crate) fn step_view_zoom(&mut self, mode: ViewMode, steps: i32, cx: &mut Context<Self>) {
        let key = mode.zoom_key();
        let current = self.settings.number(key) as i32;
        let next = view_zoom::next_percent(mode, current, steps);
        if next != current {
            self.set_setting(key, next.into(), cx);
        }
    }

    fn finish_column_resize(&mut self, cx: &mut Context<Self>) {
        self.finish_pane_resize(cx);
        if let Some(resize) = self.assets.list_column_resize.take() {
            let width = resize.preview_width.round() as i32;
            if width as f32 != resize.column.width(&self.settings) {
                let mut widths = self
                    .settings
                    .values
                    .get("listColumnWidths")
                    .and_then(serde_json::Value::as_object)
                    .cloned()
                    .unwrap_or_default();
                widths.insert(resize.column.id().into(), width.into());
                self.set_setting("listColumnWidths", widths.into(), cx);
            }
            cx.notify();
        }
        self.assets.column_resize = None;
        let Some(width) = self.assets.column_width_preview.take() else {
            return;
        };
        let width = width.round() as i32;
        if f64::from(width) != self.settings.number("columnWidth") {
            self.set_setting("columnWidth", width.into(), cx);
        }
        cx.notify();
    }

    fn handle_file_zoom_scroll(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page != Page::Files
            || self.dialog.is_some()
            || !self.settings.bool("wheelZoomEnabled")
            || !event.modifiers.secondary(cx)
            || !crate::views::interaction::zoom_modifiers(
                event.modifiers,
                cx.platform_info().is_mac(),
            )
            || event.modifiers.alt
            || event.source != ScrollSource::Pointer
        {
            self.pointer.zoom_scroll.reset();
            return;
        }
        if event.touch_phase == TouchPhase::Started {
            self.pointer.zoom_scroll.reset();
        }
        let pane = self
            .pointer
            .panes
            .borrow()
            .iter()
            .find_map(|(index, bounds)| bounds.contains(&event.position).then_some(*index))
            .unwrap_or(self.tab().active_pane());
        let mode = self.tab().mode_for(pane);
        let steps = self.pointer.zoom_scroll.consume(mode, event.delta);
        self.step_view_zoom(mode, steps, cx);
        if event.touch_phase == TouchPhase::Ended {
            self.pointer.zoom_scroll.reset();
        }
        window.prevent_default();
        cx.stop_propagation();
    }

    pub(super) fn file_viewport(&self, cx: &Context<Self>) -> impl IntoElement {
        let viewport = self.pointer.viewport.clone();
        #[cfg(all(feature = "visual-test", target_os = "macos"))]
        let paint_probe = (
            aether_core::RequestKey {
                tab_id: self.tab().id,
                pane_id: self.tab().pane().id,
                generation: self.tab().pane().generation,
            },
            self.pointer.rows.clone(),
        );
        let owner = cx.entity_id();
        let weak = cx.entity().downgrade();
        canvas(
            move |bounds, window, cx| {
                let resized = viewport.borrow().size != bounds.size;
                *viewport.borrow_mut() = bounds;
                if resized {
                    cx.notify(owner);
                }
                window.insert_hitbox(bounds, HitboxBehavior::Normal)
            },
            move |_bounds, hitbox, window, _| {
                #[cfg(all(feature = "visual-test", target_os = "macos"))]
                if paint_probe
                    .1
                    .borrow()
                    .values()
                    .any(|row| _bounds.intersects(row))
                {
                    crate::ui_test::responsiveness::painted(paint_probe.0);
                }
                // Capture before nested scrollers consume Command+wheel; honor menu occlusion.
                let scroll_owner = weak.clone();
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && hitbox.should_handle_scroll(window) {
                        let _ = scroll_owner.update(cx, |this, cx| {
                            this.handle_file_zoom_scroll(event, window, cx)
                        });
                    }
                });
                let resize = weak.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    let _ = resize.update(cx, |this, cx| {
                        if this.update_pane_resize(event, cx) {
                            window.prevent_default();
                            cx.stop_propagation();
                            return;
                        }
                        if let Some(gesture) = this.assets.list_column_resize.as_mut() {
                            if event.pressed_button == Some(MouseButton::Left) {
                                gesture.update(f32::from(event.position.x));
                            } else {
                                this.assets.list_column_resize = None;
                            }
                            window.prevent_default();
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                        let Some(gesture) = this.assets.column_resize.as_ref() else {
                            return;
                        };
                        if event.pressed_button == Some(MouseButton::Left) {
                            this.assets.column_width_preview = Some(
                                (gesture.width
                                    + f32::from(event.position.x - gesture.start_x)
                                        / gesture.scale)
                                    .clamp(200., 600.),
                            );
                        } else {
                            this.assets.column_resize = None;
                            this.assets.column_width_preview = None;
                        }
                        window.prevent_default();
                        cx.stop_propagation();
                        cx.notify();
                    });
                });
                let release = weak.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        let _ = release.update(cx, |this, cx| this.finish_column_resize(cx));
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }
}
