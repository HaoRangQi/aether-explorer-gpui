//! 旧协议只做只读数据投影；窗口和缩略图由 skin_tree 统一解释。
use crate::{app::Explorer, state::Page};
use aether_core::skin_plugins::{Region, compatibility::Viewport};

impl Explorer {
    pub(crate) fn composed(&self) -> bool {
        self.appearance.skin.layout.composition.is_some() || self.appearance.skin.ui.is_some()
    }
    pub(super) fn resolve_composition(&mut self, width: f32, height: f32) {
        let skin = self.appearance.skin.clone();
        if let Some(plan) = skin.layout.composition {
            self.appearance.vertical = plan
                .at_width(width)
                .iter()
                .any(|r| matches!(r,Region::Tabs(e) if e.side()));
        } else if let Some(ui) = &skin.ui
            && !ui.canvas
        {
            self.appearance.vertical = ui.at_width(width).vertical_tabs();
        }
        let preview = self.show_preview
            && self.page == Page::Files
            && !self.plugin_workbench.result_open
            && !self.plugin_workbench.commands_open;
        let ui = skin.resolved_ui(Viewport {
            width,
            height,
            tab_rows: self.vertical_tab_rows(),
            vertical: self.vertical_tabs(),
            sidebar: self.sidebar_visible && self.page != Page::Settings,
            preview: preview.then(|| {
                self.preview_panel_width() + 2. * f32::from(self.geometry().preview_inset)
            }),
            dark: self.dark,
        });
        if self.appearance.ui.as_ref() != &ui {
            self.appearance.ui = std::sync::Arc::new(ui);
        }
        self.resolve_skin_canvas(width);
    }
}
