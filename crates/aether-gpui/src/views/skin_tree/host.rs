//! 有状态原生控件是语义叶子；位置、尺寸和组合始终由节点树决定。
use super::*;
use crate::views::glass::{GlassBackend, integration::Slot};

impl Explorer {
    pub(super) fn skin_host_widget(
        &mut self,
        name: Widget,
        row: bool,
        tools: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        Some(match name {
            Widget::Logo => crate::views::expressive::brand_mark().into_any_element(),
            Widget::WindowControls => return self.skin_window_controls(window, cx),
            Widget::TabMenu => self.skin_tab_menu(cx),
            Widget::Toolbar if tools => {
                let element = self.render_toolbar(window, cx);
                self.skin_measured(true, element, cx)
            }
            Widget::SidebarNavigation if self.page != Page::Settings => {
                self.prepare_navigation_tree(cx);
                self.render_sidebar_navigation(cx)
            }
            Widget::SidebarFooter => self.render_sidebar_footer(cx),
            Widget::NavigationShortcuts if self.page != Page::Settings => self.scene_navigation(
                !row,
                if row {
                    window.viewport_size().width.into()
                } else {
                    window.viewport_size().height.into()
                },
                cx,
            ),
            Widget::Artwork => img(self.appearance.banner.clone()?)
                .size_full()
                .object_fit(ObjectFit::Fill)
                .into_any_element(),
            Widget::SidebarSurface => self.canvas_surface(Some(Slot::Sidebar), tools),
            Widget::ToolbarSurface => self.canvas_surface(Some(Slot::Toolbar), tools),
            Widget::PanelSurface => self.canvas_surface(None, tools),
            Widget::ActionsSurface if tools => self.skin_actions_surface(window, cx),
            Widget::Glass if self.wallpaper_glass_mode() && tools => {
                self.glass_panel_probe().into_any_element()
            }
            _ => return None,
        })
    }

    pub(super) fn canvas_surface_fill(&self, lens: Option<Slot>, tools: bool) -> Rgba {
        let decision = self.glass_decision();
        let base = if lens == Some(Slot::Sidebar) {
            self.navigation_tokens().block
        } else {
            theme::tokens().panel
        };
        if !tools || !self.transparent_surfaces_allowed() {
            base.alpha(1.)
        } else {
            match decision.effective {
                // 原生窗口已经在根层按用户选择的不透明度着色。
                GlassBackend::Native if lens.is_none() && self.custom_panel_color() => base,
                GlassBackend::Native => rgba(0),
                // 光学层只给导航区着色一次，文件区保留连续的壁纸和自己的面板色。
                GlassBackend::WallpaperLens if lens.is_some() => rgba(0),
                GlassBackend::Solid if decision.requested != GlassBackend::Solid => base.alpha(1.),
                _ if lens.is_none() => self.panel_background(),
                _ if self.assets.wallpaper.is_some() => base.opacity(0.46),
                _ => base,
            }
        }
    }

    // 背景槽只占父容器的绘制范围，不参与排版、焦点或命中。
    fn canvas_surface(&self, lens: Option<Slot>, tools: bool) -> AnyElement {
        div()
            .absolute()
            .inset_0()
            .bg(self.canvas_surface_fill(lens, tools))
            .when_some(
                lens.filter(|_| tools && self.wallpaper_glass_mode()),
                |d, slot| d.child(self.glass_probe(slot, 0)),
            )
            .into_any_element()
    }

    pub(super) fn skin_measured(
        &self,
        toolbar: bool,
        element: AnyElement,
        cx: &Context<Self>,
    ) -> AnyElement {
        let width = if toolbar {
            self.skin_ui.toolbar_width.clone()
        } else {
            self.skin_ui.status_width.clone()
        };
        let entity = cx.entity().downgrade();
        div()
            .relative()
            .w_full()
            .flex_shrink_0()
            .child(element)
            .child(
                canvas(
                    move |bounds, _, cx| {
                        let value = f32::from(bounds.size.width);
                        if width.get().is_none_or(|old| (old - value).abs() > 0.5) {
                            width.set(Some(value));
                            let _ = entity.update(cx, |_, cx| cx.notify());
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .into_any_element()
    }
}
