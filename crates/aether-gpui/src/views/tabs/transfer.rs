use super::*;
use crate::state::{closed_tabs, closed_tabs::ClosedTabs, tab_transfer};
use aether_platform_macos::menu::MenuEntry;

pub(super) enum Insertion {
    At(usize),
    NewWindow,
}

pub(super) fn commit(
    source: &WeakEntity<Explorer>,
    source_window: AnyWindowHandle,
    target: &WeakEntity<Explorer>,
    target_window: AnyWindowHandle,
    ids: &[u64],
    insertion: Insertion,
    cx: &mut App,
) -> bool {
    let boundary = match insertion {
        Insertion::At(boundary) => boundary,
        Insertion::NewWindow => 0,
    };
    if source.entity_id() == target.entity_id() {
        return source_window
            .update(cx, |_, _, cx| {
                source
                    .update(cx, |this, cx| {
                        if !this.can_transfer_tabs() || ids.len() != 1 {
                            return false;
                        }
                        tab_transfer::reorder(
                            &mut this.tabs,
                            &mut this.active_tab,
                            ids[0],
                            boundary,
                        );
                        cx.notify();
                        true
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false);
    }
    let Some(source_entity) = source.upgrade() else {
        return false;
    };
    let Some(target_entity) = target.upgrade() else {
        return false;
    };
    let source_state = source_entity.read(cx);
    let target_state = target_entity.read(cx);
    if !source_state.can_transfer_tabs()
        || !target_state.can_transfer_tabs()
        || !std::sync::Arc::ptr_eq(&source_state.services, &target_state.services)
        || source_state.paths.data != target_state.paths.data
    {
        return false;
    }
    let moved = target_window
        .update(cx, |_, window, cx| {
            target_entity.update(cx, |destination, cx| {
                let batch = source
                    .update(cx, |origin, cx| {
                        let mut batch =
                            tab_transfer::take(&mut origin.tabs, &mut origin.active_tab, ids)?;
                        origin.search_generation += 1;
                        origin.preview_generation += 1;
                        origin.preview_attachment = None;
                        origin.native_preview = None;
                        origin.quick_look_session = None;
                        for tab in &mut batch.tabs {
                            tab_transfer::suspend(tab);
                        }
                        cx.notify();
                        Some(batch)
                    })
                    .ok()
                    .flatten();
                let Some(batch) = batch else {
                    return false;
                };
                if matches!(insertion, Insertion::NewWindow) {
                    destination.tabs.clear();
                } else {
                    tab_transfer::suspend(destination.tab_mut());
                }
                tab_transfer::insert(
                    &mut destination.tabs,
                    &mut destination.active_tab,
                    batch,
                    boundary,
                );
                destination.resume_tab(window, cx);
                true
            })
        })
        .unwrap_or(false);
    if moved {
        let _ = source_window.update(cx, |_, window, cx| {
            let empty = source
                .update(cx, |this, cx| {
                    if this.tabs.is_empty() {
                        true
                    } else {
                        this.resume_tab(window, cx);
                        false
                    }
                })
                .unwrap_or(true);
            if empty {
                window.remove_window();
            }
        });
        if !crate::ui_test::is_running_smoke() {
            let _ = target_window.update(cx, |_, window, _| window.activate_window());
        }
    }
    moved
}

pub(crate) fn detach(
    source: &WeakEntity<Explorer>,
    source_window: AnyWindowHandle,
    ids: &[u64],
    position: ScreenPoint,
    frame: ScreenRect,
    cx: &mut App,
) -> Option<AnyWindowHandle> {
    let source_entity = source.upgrade()?;
    let state = source_entity.read(cx);
    if !state.can_transfer_tabs() || ids.is_empty() {
        return None;
    }
    if state.tabs.len() == 1 && ids == [state.tabs[0].id] {
        let _ = source_window.update(cx, |_, window, _| {
            if let Some(view) = ns_view(window) {
                let mut rect = frame;
                rect.x = position.x - 150.;
                rect.y = position.y - 24.;
                let rect = native::clamp_frame_to_visible_screen(rect, position).unwrap_or(rect);
                unsafe {
                    let _ = native::set_frame(view, rect);
                }
            }
        });
        return Some(source_window);
    }
    let location = state
        .tabs
        .iter()
        .find(|tab| tab.id == ids[0])?
        .pane()
        .location
        .clone();
    let services = state.services.clone();
    let paths = state.paths.clone();
    let settings = state.settings.clone();
    let placement = ScreenRect {
        x: position.x - 150.,
        y: position.y - 24.,
        width: frame.width.max(900.),
        height: frame.height.max(600.),
    };
    let placement = native::clamp_frame_to_visible_screen(placement, position).unwrap_or(placement);
    let bounds = Bounds::new(
        point(px(placement.x), px(placement.y)),
        size(px(placement.width), px(placement.height)),
    );
    let (handle, entity) =
        match crate::app::create_window(services, paths, location, Some(bounds), false, cx) {
            Ok(created) => created,
            Err(error) => {
                let _ = source.update(cx, |this, cx| {
                    this.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                });
                return None;
            }
        };
    entity.update(cx, |this, _| {
        this.settings = settings;
    });
    if commit(
        source,
        source_window,
        &entity.downgrade(),
        handle,
        ids,
        Insertion::NewWindow,
        cx,
    ) {
        Some(handle)
    } else {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
        None
    }
}

impl Explorer {
    pub(crate) fn move_tab_to_new_window(
        &mut self,
        id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = cx.entity().downgrade();
        let source_window = Window::window_handle(window);
        let Some(geometry) = geometry(window) else {
            return;
        };
        let position = ScreenPoint {
            x: geometry.frame.x + 180.,
            y: geometry.frame.y + 70.,
        };
        cx.defer(move |cx| {
            detach(&source, source_window, &[id], position, geometry.frame, cx);
        });
    }
    pub(crate) fn tab_menu(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let current = cx.entity_id();
        let available = self.can_transfer_tabs();
        let destinations: Vec<_> = cx
            .global::<Windows>()
            .0
            .iter()
            .filter_map(|(handle, weak)| {
                let entity = weak.upgrade()?;
                if entity.entity_id() == current {
                    return None;
                }
                let other = entity.read(cx);
                if other.paths.data != self.paths.data || !other.can_transfer_tabs() {
                    return None;
                }
                Some((
                    *handle,
                    weak.clone(),
                    format!(
                        "{} · {}",
                        other.tab().title(),
                        self.t("{count} 个标签", "{count} tabs")
                            .replace("{count}", &other.tabs.len().to_string())
                    ),
                ))
            })
            .collect();
        let children = |base: i64| {
            destinations
                .iter()
                .enumerate()
                .map(|(i, _)| {
                    let title = destinations[i].2.clone();
                    MenuEntry {
                        id: base + i as i64,
                        title,
                        enabled: available,
                        icon_path: None,
                        color_swatch: None,
                        children: vec![],
                    }
                })
                .collect::<Vec<_>>()
        };
        let closed = cx
            .try_global::<ClosedTabs>()
            .map(|closed| {
                closed
                    .records(&self.paths.data)
                    .iter()
                    .filter_map(|record| {
                        let action = closed_tabs::menu_action(record.id)?;
                        let location = record.location();
                        Some((
                            action,
                            format!(
                                "{} — {}",
                                crate::state::location_title(location),
                                crate::app::location_display(location)
                            ),
                        ))
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let has_closed = !closed.is_empty();
        let closed_children = closed
            .into_iter()
            .map(|(id, title)| MenuEntry {
                id,
                title,
                enabled: available,
                icon_path: None,
                color_swatch: None,
                children: vec![],
            })
            .collect::<Vec<_>>();
        let entries = vec![
            MenuEntry {
                id: 6,
                title: self.t("复制标签", "Duplicate tab"),
                enabled: available,
                icon_path: None,
                color_swatch: None,
                children: vec![],
            },
            MenuEntry {
                id: 1,
                title: self.t("移到新窗口", "Move to new window"),
                enabled: available && self.tabs.len() > 1,
                icon_path: None,
                color_swatch: None,
                children: vec![],
            },
            MenuEntry {
                id: 2,
                title: self.t("移到窗口…", "Move to window…"),
                enabled: available && !destinations.is_empty(),
                icon_path: None,
                color_swatch: None,
                children: children(100),
            },
            MenuEntry {
                id: 3,
                title: self.t("将此窗口并入…", "Merge this window into…"),
                enabled: available && !destinations.is_empty(),
                icon_path: None,
                color_swatch: None,
                children: children(1000),
            },
            MenuEntry {
                id: 4,
                title: self.t("重新打开关闭的标签", "Reopen closed tab"),
                enabled: available && has_closed,
                icon_path: None,
                color_swatch: None,
                children: vec![],
            },
            MenuEntry {
                id: 5,
                title: self.t("最近关闭的标签", "Recently closed tabs"),
                enabled: available && has_closed,
                icon_path: None,
                color_swatch: None,
                children: closed_children,
            },
        ];
        let Some(view) = ns_view(window) else {
            return;
        };
        let selection = unsafe { aether_platform_macos::menu::popup_for_view(view, &entries) };
        self.native_dialog_in(
            selection,
            window,
            cx,
            move |this, result, window, cx| match result {
                Ok(Some(1)) => this.move_tab_to_new_window(id, window, cx),
                Ok(Some(4)) => this.reopen_closed_tab(None, window, cx),
                Ok(Some(6)) => this.duplicate_tab(id, window, cx),
                Ok(Some(action)) => {
                    if let Some(record) = closed_tabs::parse_menu_action(action) {
                        this.reopen_closed_tab(Some(record), window, cx);
                        return;
                    }
                    let whole = action >= 1000;
                    let index = (action - if whole { 1000 } else { 100 }) as usize;
                    if let Some((target_window, target, _)) = destinations.get(index).cloned() {
                        let ids = if whole {
                            this.tabs.iter().map(|tab| tab.id).collect()
                        } else {
                            vec![id]
                        };
                        let source = cx.entity().downgrade();
                        let source_window = Window::window_handle(window);
                        cx.defer(move |cx| {
                            commit(
                                &source,
                                source_window,
                                &target,
                                target_window,
                                &ids,
                                Insertion::At(usize::MAX),
                                cx,
                            );
                        });
                    }
                }
                Err(error) => {
                    this.error = Some(crate::i18n::display_error(error));
                    cx.notify();
                }
                _ => {}
            },
        );
    }
}
