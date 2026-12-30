//! 有状态原生控件是语义叶子；位置、尺寸和组合始终由节点树决定。
use super::*;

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
            Widget::Glass if self.wallpaper_glass_mode() && tools => {
                self.glass_panel_probe().into_any_element()
            }
            _ => return None,
        })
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
