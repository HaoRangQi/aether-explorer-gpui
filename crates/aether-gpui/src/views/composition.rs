//! 同一份停靠计划用于缩略图和窗口。内容区只创建一次，所有业务交互仍由原组件处理。
use crate::{app::Explorer, state::Page, ui_test::probe};
use aether_core::skin_plugins::{Region, Regions};
use gpui_kit::{prelude::*, *};

#[derive(Clone, Copy)]
pub(super) struct Dock {
    regions: Regions,
    sidebar: bool,
    preview: bool,
    pub(super) toolbar_width: f32,
    pub(super) status_width: f32,
}

impl Dock {
    fn new(regions: Regions, width: f32, rail: f32, sidebar: bool, preview: Option<f32>) -> Self {
        let tabs = regions
            .iter()
            .any(|r| matches!(r, Region::Tabs(e) if e.side()));
        let reserve = 340. + if tabs { rail } else { 0. };
        let sidebar = sidebar && width >= reserve + rail;
        let preview = preview.filter(|p| width >= reserve + *p + if sidebar { rail } else { 0. });
        let mut remaining = width;
        let mut toolbar_width = width;
        let mut status_width = width;
        for region in regions {
            match region {
                Region::Tabs(e) if e.side() => remaining -= rail,
                Region::Sidebar(_) if sidebar => remaining -= rail,
                Region::Preview(_) => remaining -= preview.unwrap_or_default(),
                Region::Toolbar(_) => toolbar_width = remaining,
                Region::Status(_) => status_width = remaining,
                _ => {}
            }
        }
        Self {
            regions,
            sidebar,
            preview: preview.is_some(),
            toolbar_width,
            status_width,
        }
    }
}

pub(super) fn compose(
    regions: Regions,
    center: AnyElement,
    mut component: impl FnMut(Region) -> Option<AnyElement>,
) -> AnyElement {
    regions.into_iter().rev().fold(center, |inner, region| {
        let Some(part) = component(region) else {
            return inner;
        };
        let edge = region.edge();
        let pair = if edge.leading() {
            [part, inner]
        } else {
            [inner, part]
        };
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .when(!edge.side(), |d| d.flex_col())
            .children(pair)
            .into_any_element()
    })
}

impl Explorer {
    pub(crate) fn composed(&self) -> bool {
        self.appearance.skin.layout.composition.is_some() || self.appearance.skin.ui.is_some()
    }

    pub(super) fn resolve_composition(&mut self, width: f32) {
        if let Some(ui) = &self.appearance.skin.ui {
            self.appearance.vertical = ui.at_width(width).vertical_tabs();
            return;
        }
        let Some(plan) = self.appearance.skin.layout.composition else {
            return;
        };
        let regions = plan.at_width(width);
        self.appearance.vertical = regions
            .iter()
            .any(|r| matches!(r, Region::Tabs(e) if e.side()));
        let preview = self.show_preview
            && self.page == Page::Files
            && !self.plugin_workbench.result_open
            && !self.plugin_workbench.commands_open;
        self.appearance.dock = Some(Dock::new(
            regions,
            width,
            self.geometry().sidebar_width.into(),
            self.sidebar_visible && self.page != Page::Settings,
            preview.then(|| {
                self.preview_panel_width() + 2. * f32::from(self.geometry().preview_inset)
            }),
        ));
    }

    pub(super) fn render_composition(
        &mut self,
        dock: Dock,
        center: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.prepare_tabs_layout();
        let tokens = self.navigation_tokens();
        let header = div()
            .relative()
            .flex()
            .flex_shrink_0()
            .h(px(64.))
            .items_center()
            .overflow_hidden()
            .bg(tokens.block)
            .when_some(self.appearance.banner.clone(), |d, art| {
                d.child(
                    img(art)
                        .absolute()
                        .right_0()
                        .w(px(650.))
                        .h_full()
                        .object_fit(ObjectFit::Fill),
                )
            })
            .child(
                div()
                    .w(px(220.))
                    .child(self.render_sidebar_brand(false, window, cx)),
            )
            .child(self.sidebar_toggle(cx));
        let body = compose(dock.regions, probe("dock-files", center), |region| {
            let (name, part) = match region {
                Region::Tabs(edge) if edge.side() => ("dock-tabs", self.render_vertical_tabs(cx)),
                Region::Tabs(_) => (
                    "dock-tabs",
                    div()
                        .h(px(44.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .px_3()
                        .bg(tokens.block)
                        .child(self.horizontal_tab_region(window, cx))
                        .into_any_element(),
                ),
                Region::Sidebar(_) if dock.sidebar => ("dock-sidebar", self.render_sidebar(cx)),
                Region::Preview(_) if dock.preview => {
                    ("dock-preview", self.render_preview(window, cx))
                }
                Region::Toolbar(_)
                    if self.page == Page::Files
                        && !self.plugin_workbench.showing_directory_table() =>
                {
                    ("dock-toolbar", self.render_toolbar(window, cx))
                }
                Region::Status(_) if self.page == Page::Files => {
                    ("dock-status", self.render_status(window, cx))
                }
                _ => return None,
            };
            Some(probe(name, part))
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .child(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Dock, Region};
    use aether_core::skin_plugins::Edge::*;
    #[test]
    fn nested_widths_reserve_the_center_without_changing_preferences() {
        let regions = [
            Region::Tabs(Left),
            Region::Toolbar(Top),
            Region::Sidebar(Right),
            Region::Preview(Left),
            Region::Status(Bottom),
        ];
        let wide = Dock::new(regions, 1320., 220., true, Some(340.));
        assert!(wide.sidebar && wide.preview);
        assert_eq!((wide.toolbar_width, wide.status_width), (1100., 540.));
        let compact = Dock::new(regions, 900., 220., true, Some(340.));
        assert!(compact.sidebar && !compact.preview);
        let narrow = Dock::new(regions, 720., 220., true, Some(340.));
        assert!(!narrow.sidebar && !narrow.preview);
    }
}
