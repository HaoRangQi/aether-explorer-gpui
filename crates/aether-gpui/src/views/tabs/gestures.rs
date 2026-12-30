use super::*;
use native::{DragPhase, DragSample};
use std::time::Duration;

impl Explorer {
    pub(crate) fn press_tab(
        &mut self,
        ids: Vec<u64>,
        whole_window: bool,
        position: Point<Pixels>,
        window: &Window,
    ) {
        self.tab_ui.suppress_click = false;
        if !whole_window && !self.can_transfer_tabs() {
            return;
        }
        if let Some(start) = screen_position(position, window) {
            self.tab_ui.pressed = Some(Pressed {
                ids,
                whole_window,
                group_drag: false,
                start,
            });
        }
    }
    pub(super) fn press_tab_group(
        &mut self,
        ids: Vec<u64>,
        position: Point<Pixels>,
        window: &Window,
    ) {
        self.press_tab(ids, false, position, window);
        if let Some(pressed) = &mut self.tab_ui.pressed {
            pressed.group_drag = true;
        }
    }
    pub(super) fn tab_pointer_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(position) = screen_position(event.position, window) else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.tab_ui.pressed = None;
            return;
        }
        if cx.global::<Windows>().1.is_none() {
            let Some(pressed) = self.tab_ui.pressed.as_ref() else {
                return;
            };
            let threshold = if pressed.whole_window { 3. } else { 6. };
            if (position.x - pressed.start.x).hypot(position.y - pressed.start.y) < threshold {
                return;
            }
            let pressed = self.tab_ui.pressed.take().unwrap();
            self.tab_ui.suppress_click = true;
            let Some(origin) = geometry(window) else {
                return;
            };
            if pressed.whole_window && origin.fullscreen {
                return;
            }
            let tracker = if crate::ui_test::is_running_smoke() {
                None
            } else {
                match native::DragTracker::new() {
                    Ok(tracker) => Some(tracker),
                    Err(error) => {
                        self.error = Some(crate::i18n::display_error(error));
                        cx.notify();
                        return;
                    }
                }
            };
            let preview = None;
            let preview_number = None;
            crate::app::startup_trace("tab drag session started");
            cx.global_mut::<Windows>().1 = Some(DragSession {
                source: cx.entity().downgrade(),
                source_window: Window::window_handle(window),
                ids: pressed.ids,
                whole_window: pressed.whole_window,
                group_drag: pressed.group_drag,
                origin,
                start: pressed.start,
                position,
                tracker,
                target: None,
                target_group: None,
                hovered_at: Instant::now(),
                raised: false,
                preview,
                preview_number,
                invalid: false,
                target_lost: false,
            });
            if !crate::ui_test::is_running_smoke() {
                poll(cx);
            }
            cx.notify();
        }
        if crate::ui_test::is_running_smoke() {
            cx.defer(move |cx| {
                sample(
                    DragSample {
                        position,
                        phase: DragPhase::Moved,
                    },
                    cx,
                )
            });
        }
    }
    pub(super) fn tab_pointer_up(
        &mut self,
        event: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tab_ui.pressed = None;
        if crate::ui_test::is_running_smoke()
            && event.button == MouseButton::Left
            && let Some(position) = screen_position(event.position, window)
        {
            cx.defer(move |cx| {
                sample(
                    DragSample {
                        position,
                        phase: DragPhase::Released,
                    },
                    cx,
                )
            });
        }
    }
    pub(crate) fn tab_input_layer(&self, cx: &Context<Self>) -> impl IntoElement {
        let weak = cx.entity().downgrade();
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let moved = weak.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ =
                            moved.update(cx, |this, cx| this.tab_pointer_move(event, window, cx));
                    }
                });
                let released = weak.clone();
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ =
                            released.update(cx, |this, cx| this.tab_pointer_up(event, window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }
}

fn poll(cx: &mut App) {
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
            let running = cx.update(|cx| {
                let Some(session) = cx.global::<Windows>().1.as_ref() else {
                    return false;
                };
                let samples = session
                    .tracker
                    .as_ref()
                    .map(|t| t.drain())
                    .unwrap_or_default();
                let gone = session.source.upgrade().is_none();
                let latest = session.position;
                if gone || cx.active_window().is_none() {
                    sample(
                        DragSample {
                            position: latest,
                            phase: DragPhase::Cancelled,
                        },
                        cx,
                    );
                } else if samples.is_empty() {
                    sample(
                        DragSample {
                            position: latest,
                            phase: DragPhase::Moved,
                        },
                        cx,
                    );
                } else {
                    for event in samples {
                        sample(event, cx);
                    }
                }
                cx.global::<Windows>().1.is_some()
            });
            if !running {
                break;
            }
        }
    })
    .detach();
}

fn clear_indicators(cx: &mut App) {
    for (_, weak) in cx.global::<Windows>().0.clone() {
        let _ = weak.update(cx, |this, cx| {
            if this.tab_ui.indicator.take().is_some() {
                cx.notify();
            }
        });
    }
}

pub(crate) fn cancel(cx: &mut App) {
    if let Some(session) = cx.global::<Windows>().1.as_ref() {
        let position = session.position;
        sample(
            DragSample {
                position,
                phase: DragPhase::Cancelled,
            },
            cx,
        );
    }
}

pub(crate) fn sample(mut event: DragSample, cx: &mut App) {
    let Some(mut session) = cx.global_mut::<Windows>().1.take() else {
        return;
    };
    session.position = event.position;
    // 保存设置时仍允许移动窗口，但不能借拖窗转移标签或关闭源窗口。
    let (valid, can_transfer) = session
        .source_window
        .update(cx, |_, _, cx| {
            let Some(source) = session.source.upgrade() else {
                return (false, false);
            };
            let source = source.read(cx);
            let valid = source.dialog.is_none()
                && !source.path_editing
                && session
                    .ids
                    .iter()
                    .all(|id| source.tabs.iter().any(|tab| tab.id == *id));
            (valid, valid && source.can_transfer_tabs())
        })
        .unwrap_or_default();
    if !valid || (!session.whole_window && !can_transfer) {
        event.phase = DragPhase::Cancelled;
    }
    session.target_lost |= session
        .target
        .as_ref()
        .is_some_and(|(handle, _, _)| handle.update(cx, |_, _, _| ()).is_err());
    if session.preview.is_none() && !session.whole_window && event.phase == DragPhase::Moved {
        let escaped_strip = session
            .source
            .update(cx, |this, _| {
                let strip = *this.tab_ui.strip.borrow();
                let horizontal_escape = if this.vertical_tabs() {
                    event.position.x < session.origin.content.x + f32::from(strip.left()) - 24.
                        || event.position.x
                            > session.origin.content.x + f32::from(strip.right()) + 24.
                } else {
                    false
                };
                horizontal_escape
                    || event.position.y < session.origin.content.y + f32::from(strip.top()) - 24.
                    || event.position.y > session.origin.content.y + f32::from(strip.bottom()) + 24.
                    || event.position.x < session.origin.frame.x
                    || event.position.x > session.origin.frame.x + session.origin.frame.width
            })
            .unwrap_or(false);
        if escaped_strip {
            session.preview = session
                .source
                .update(cx, |this, cx| {
                    strip::open_preview(this, &session.ids, event.position, cx).ok()
                })
                .ok()
                .flatten();
            session.preview_number = session.preview.and_then(|handle| {
                handle
                    .update(cx, |_, window, _| geometry(window).map(|g| g.window_number))
                    .ok()
                    .flatten()
            });
        }
    }
    let mut excluded = Vec::new();
    if session.whole_window {
        excluded.push(session.origin.window_number);
    }
    if let Some(number) = session.preview_number {
        excluded.push(number);
    }
    let top = if !can_transfer || crate::ui_test::is_running_smoke() {
        None
    } else {
        native::window_at_point(event.position, &excluded)
            .ok()
            .flatten()
    };
    let mut target = None;
    let mut target_group = None;
    let mut invalid_landing = false;
    for (handle, weak) in cx.global::<Windows>().0.clone().into_iter().rev() {
        if !can_transfer {
            break;
        }
        if session.whole_window && weak.entity_id() == session.source.entity_id() {
            continue;
        }
        let hit = handle
            .update(cx, |_, window, cx| {
                let g = geometry(window)?;
                if !point_in_rect(event.position, g.frame) {
                    return None;
                }
                if !crate::ui_test::is_running_smoke() && top != Some(g.window_number) {
                    return None;
                }
                let entity = weak.upgrade()?;
                let state = entity.read(cx);
                let local = point(
                    px(event.position.x - g.content.x),
                    px(event.position.y - g.content.y),
                );
                let over_strip = state.tab_ui.strip.borrow().contains(&local);
                let vertical = state.vertical_tabs();
                let landing = if over_strip && state.can_transfer_tabs() {
                    if vertical {
                        state.vertical_tab_landing(local)
                    } else {
                        Some(TabLanding {
                            boundary: state
                                .tab_ui
                                .bounds
                                .borrow()
                                .iter()
                                .filter(|(_, b)| local.x > b.center().x)
                                .count(),
                            group: None,
                        })
                    }
                } else {
                    None
                };
                Some((over_strip, landing, vertical))
            })
            .ok()
            .flatten();
        if let Some((over_strip, landing, vertical)) = hit {
            // Content rejects tab drops, but is an ordinary window-move landing.
            invalid_landing = landing.is_none() && (over_strip || !session.whole_window);
            if let Some(landing) = landing {
                if vertical {
                    target_group = Some(landing.group);
                }
                target = Some((handle, weak, landing.boundary));
            }
            break;
        }
    }
    let identity = |target: &Option<(AnyWindowHandle, WeakEntity<Explorer>, usize)>| {
        target.as_ref().map(|(h, _, _)| h.window_id())
    };
    if identity(&target) != identity(&session.target) {
        session.hovered_at = Instant::now();
        session.raised = false;
    }
    clear_indicators(cx);
    if let Some((handle, weak, boundary)) = &target {
        let _ = weak.update(cx, |this, cx| {
            this.tab_ui.indicator = Some(*boundary);
            let g = this.tab_ui.strip.borrow();
            let local = handle
                .update(cx, |_, window, _| {
                    geometry(window).map(|g| {
                        point(
                            px(event.position.x - g.content.x),
                            px(event.position.y - g.content.y),
                        )
                    })
                })
                .ok()
                .flatten();
            if let Some(local) = local {
                let vertical = this.vertical_tabs();
                let position = f32::from(if vertical { local.y } else { local.x });
                let start = f32::from(if vertical { g.top() } else { g.left() });
                let end = f32::from(if vertical { g.bottom() } else { g.right() });
                let delta = if position < start + 30. {
                    12.
                } else if position > end - 30. {
                    -12.
                } else {
                    0.
                };
                if delta != 0. {
                    let scroll = this.tab_ui.scroll.offset();
                    this.tab_ui.scroll.set_offset(if vertical {
                        point(px(0.), (scroll.y + px(delta)).min(px(0.)))
                    } else {
                        point((scroll.x + px(delta)).min(px(0.)), px(0.))
                    });
                }
            }
            cx.notify();
        });
        if !session.raised
            && session.hovered_at.elapsed() >= Duration::from_millis(600)
            && !crate::ui_test::is_running_smoke()
        {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
            session.raised = true;
        }
    }
    if target.is_some() {
        session.target_lost = false;
    }
    session.target = target;
    session.target_group = target_group;
    session.invalid = invalid_landing;
    // 快速短拖可能在第一次轮询前就松开；最后一个坐标同样要落到窗口上。
    if session.whole_window
        && (event.phase == DragPhase::Moved
            || (event.phase == DragPhase::Released && session.target.is_none()))
    {
        let frame = ScreenRect {
            x: session.origin.frame.x + event.position.x - session.start.x,
            y: session.origin.frame.y + event.position.y - session.start.y,
            ..session.origin.frame
        };
        let _ = session.source_window.update(cx, |_, window, _| {
            if let Some(view) = ns_view(window) {
                unsafe {
                    let _ = native::set_frame(view, frame);
                }
            }
        });
    }
    if let Some(preview) = session.preview {
        let rect = ScreenRect {
            x: event.position.x + 12.,
            y: event.position.y + 18.,
            width: 280.,
            height: 164.,
        };
        let _ = preview.update(cx, |_, window, _| {
            if let Some(view) = ns_view(window) {
                unsafe {
                    let _ = native::set_frame(view, rect);
                }
            }
        });
    }
    if event.phase == DragPhase::Moved {
        cx.global_mut::<Windows>().1 = Some(session);
        return;
    }
    clear_indicators(cx);
    crate::app::startup_trace(&format!(
        "tab drag ended {:?}; target={}, invalid={}",
        event.phase,
        session.target.is_some(),
        session.invalid
    ));
    session.tracker = None;
    if let Some(preview) = session.preview.take() {
        let _ = preview.update(cx, |_, window, _| window.remove_window());
    }
    let cancelled = event.phase == DragPhase::Cancelled || session.target_lost;
    let mut restore_frame = cancelled || session.invalid;
    if !cancelled {
        if let Some((target_window, target, boundary)) = &session.target {
            restore_frame = !transfer::commit(
                &session.source,
                session.source_window,
                target,
                *target_window,
                &session.ids,
                match &session.target_group {
                    Some(group) if !session.group_drag => {
                        transfer::Insertion::IntoGroup(*boundary, group.clone())
                    }
                    _ => transfer::Insertion::At(*boundary),
                },
                cx,
            );
        } else if !session.whole_window
            && !session.invalid
            && !point_in_rect(event.position, session.origin.frame)
        {
            transfer::detach(
                &session.source,
                session.source_window,
                &session.ids,
                event.position,
                session.origin.frame,
                cx,
            );
        }
    }
    if session.whole_window && restore_frame {
        let _ = session.source_window.update(cx, |_, window, _| {
            if let Some(view) = ns_view(window) {
                unsafe {
                    let _ = native::set_frame(view, session.origin.frame);
                }
            }
        });
    }
    let _ = session.source.update(cx, |_, cx| cx.notify());
}
