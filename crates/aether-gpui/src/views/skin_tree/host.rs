//! 有状态原生控件是语义叶子；位置、尺寸和组合始终由节点树决定。
use super::*;
use crate::views::glass::{GlassBackend, integration::Slot};

impl Explorer {
    pub(in crate::views) fn control_glass_available(&self) -> bool {
        cfg!(all(feature = "toolbar-glass", target_os = "macos"))
            && self
                .toolbar_style()
                .is_some_and(|style| style.backdrop_refraction)
    }

    pub(super) fn styled_control(
        &mut self,
        element: &aether_core::skin_plugins::canvas::Element,
        block: Div,
        path: u128,
        tools: bool,
        feedback: Option<std::rc::Rc<crate::views::glass::integration::MaterialFeedback>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use crate::views::glass::integration::ComponentPaint;
        let class = element
            .class
            .as_ref()
            .and_then(|c| self.appearance.ui.styles.get(c));
        let kind = element.material(class);
        let control = kind == Material::ControlGlass;
        let radius = element
            .style
            .radius
            .or_else(|| class?.radius)
            .unwrap_or(if control { 20 } else { 0 });
        let block = block.when(feedback.is_some(), |block| {
            let ink = color(ColorRole::PRIMARY);
            block.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        w.paint_quad(
                            outline(bounds, ink, Default::default())
                                .border_widths(px(2.))
                                .corner_radii(px(f32::from(radius))),
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
        });
        if kind == Material::Solid {
            return self.canvas_control(element, block, window, cx);
        }
        let paint = style::Paint {
            tokens: theme::tokens(),
            scale: 1.,
            navigation: Some(self.navigation_tokens()),
            inspector: Some(self.inspector_tokens()),
        };
        let background = element
            .style
            .background
            .as_deref()
            .or_else(|| class?.background.as_deref());
        let foreground = element
            .style
            .foreground
            .as_deref()
            .or_else(|| class?.foreground.as_deref())
            .map(|value| {
                let ink = paint.color(value);
                // 侧栏组件同时绘制主次文字；显式单色不混入无关主题的次要文字色。
                let muted = if value == "$navigationText" {
                    paint.navigation.unwrap_or(paint.tokens).secondary
                } else {
                    ink
                };
                [ink, muted]
            });
        let base = background
            .map(|value| paint.color(value))
            .unwrap_or(if control {
                paint.tokens.block
            } else {
                paint.tokens.panel
            });
        let block = block.rounded(px(f32::from(radius)));
        let permitted = tools && self.transparent_surfaces_allowed();
        let lens = permitted && kind == Material::Glass && self.wallpaper_glass_mode();
        let backdrop = permitted && control && self.control_glass_available();
        let opacity = element
            .style
            .opacity
            .or_else(|| class?.opacity)
            .unwrap_or(100);
        if (lens || backdrop) && opacity == 100 {
            // 由同一个底板负责正常与降级两种绘制，前景不再覆盖基础色。
            let child = self.canvas_control(element, block.bg(rgba(0)), window, cx);
            return self.assets.glass_ui.component(
                ComponentPaint {
                    feedback,
                    path,
                    radius,
                    base,
                    foreground,
                    control,
                },
                child,
                window,
                cx,
            );
        }
        let color = if !permitted || control || lens {
            base.alpha(1.)
        } else if kind == Material::Surface {
            let panel = self.canvas_surface_fill(None, tools);
            // 经典工具栏在 glass 探针给出的整块面板上绘制底色，避免再叠一层。
            let covered = self.glass_decision().effective == GlassBackend::WallpaperLens
                && self.shell() == aether_core::skin_plugins::Shell::Classic
                && element.children.iter().any(|n| {
                    matches!(
                        n,
                        Node::Slot {
                            name: Widget::Glass
                        }
                    )
                })
                && element.children.iter().any(|n| {
                    matches!(
                        n,
                        Node::Slot {
                            name: Widget::Toolbar
                        }
                    )
                });
            match background {
                None | Some("$panel") if covered => rgba(0),
                None | Some("$panel") => panel,
                _ => base.opacity(panel.a),
            }
        } else {
            match self.glass_decision().effective {
                GlassBackend::Native => rgba(0),
                GlassBackend::Solid if self.glass_decision().requested != GlassBackend::Solid => {
                    base.alpha(1.)
                }
                _ if self.assets.wallpaper.is_some() => base.opacity(0.46),
                _ => base,
            }
        };
        self.canvas_control(element, block.bg(color), window, cx)
    }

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
