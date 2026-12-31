use super::{
    components::{Change, Target},
    controls::{button, strip},
    *,
};
use crate::views::{
    glass::{GlassBackend, integration::PaintOutcome},
    skin_tree::style::Paint,
};
use aether_core::skin_plugins::canvas::Material;

fn readable(fg: Rgba, bg: Rgba) -> bool {
    let convert = |c: Rgba| gpui_kit_material::color::Color {
        r: c.r,
        g: c.g,
        b: c.b,
        a: c.a,
    };
    convert(fg).contrast(convert(bg)) >= 4.5
}

impl Explorer {
    fn material_note(&self, t: &Target, result: PaintOutcome) -> String {
        let kind = t.kind();
        if t.style.gradient.is_some() {
            return self.t("渐变只支持普通材质。", "Gradients require a plain surface.");
        }
        if kind == Material::Solid {
            return self.t("使用组件自身的背景。", "Uses the component background.");
        }
        if self.page != Page::Files || self.plugin_workbench.showing_directory_table() {
            return self.t(
                "打开文件夹预览材质。",
                "Open a folder to preview materials.",
            );
        }
        if self.assets.glass_policy.reduce_transparency {
            return self.t(
                "系统已减少透明度，使用底色。",
                "Reduce Transparency: using base color.",
            );
        }
        if self.assets.glass_policy.increase_contrast {
            return self.t(
                "系统已增强对比度，使用底色。",
                "High contrast: using base color.",
            );
        }
        if kind == Material::Surface {
            if self.glass_decision().requested != GlassBackend::Solid
                && self.glass_decision().reason.is_some()
            {
                return self.window_glass_status();
            }
            if self.glass_decision().effective == GlassBackend::Native && !self.custom_panel_color()
            {
                return self.t("透出原生窗口背景。", "Shows the native window background.");
            }
            if self.assets.wallpaper.is_none() {
                return self.t(
                    "在外观中选择并启用壁纸。",
                    "Choose and enable wallpaper in Appearance.",
                );
            }
            return if self.panel_background().a >= 1. {
                self.t(
                    "面板不透明，请调整面板色或透明度。",
                    "Reduce panel opacity to reveal wallpaper.",
                )
            } else {
                self.t("透出壁纸，不做折射。", "Wallpaper without refraction.")
            };
        }
        if kind == Material::ControlGlass {
            if !cfg!(all(feature = "toolbar-glass", target_os = "macos")) {
                return self.t(
                    "此版本不支持控件折射。",
                    "Control refraction unavailable in this build.",
                );
            }
            if !self.control_glass_available() {
                return self.t(
                    "请启用支持折射的玻璃工具栏。",
                    "Enable a refractive toolbar material.",
                );
            }
        } else if self.glass_decision().effective != GlassBackend::WallpaperLens {
            return self.window_glass_status();
        }
        if t.style.opacity.unwrap_or(100) != 100 {
            return self.t(
                "组件透明度低于 100%，使用底色。",
                "Opacity below 100%: using base color.",
            );
        }
        match result {
            PaintOutcome::Unavailable => self.t(
                "已用底色。请检查文字对比度或缩小玻璃区域。",
                "Using base color. Check contrast or reduce lens size.",
            ),
            PaintOutcome::Budget => self.t(
                "超出玻璃预算，请缩小组件或减少数量。",
                "Over budget: reduce the size or number of lenses.",
            ),
            PaintOutcome::Failed => self.t(
                "绘制失败，已恢复底色。",
                "Drawing failed. Using base color.",
            ),
            PaintOutcome::Hidden => {
                self.t("当前没有可见的折射效果。", "No visible refraction yet.")
            }
            PaintOutcome::Pending => self.t(
                "正在准备折射，暂用底色。",
                "Preparing refraction. Using base color.",
            ),
            PaintOutcome::Painted if kind == Material::ControlGlass => self.t(
                "正在折射控件后方的内容。",
                "Refracting content behind the control.",
            ),
            PaintOutcome::Painted => self.t("正在折射壁纸。", "Refracting wallpaper."),
        }
    }

    pub(super) fn studio_target(&self, draft: &Draft, cx: &Context<Self>) -> AnyElement {
        let editor = &draft.editor;
        let Some(target) = editor.list.get(editor.index) else {
            return div()
                .text_sm()
                .child(self.t(
                    "此结构没有可编辑的容器。",
                    "This layout has no editable containers.",
                ))
                .into_any_element();
        };
        let count = editor.list.len();
        let go = |next: bool| {
            let (id, symbol, title, offset) = if next {
                (
                    "studio-target-next",
                    "chevron_right",
                    self.t("下一组件", "Next component"),
                    1,
                )
            } else {
                (
                    "studio-target-prev",
                    "chevron_left",
                    self.t("上一组件", "Previous component"),
                    count - 1,
                )
            };
            let index = (editor.index + offset) % count;
            probe(
                id,
                IconButton::new(id, icon(symbol), title)
                    .button_size(ButtonSize::Small)
                    .disabled(count <= 1)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(SkinTrial {
                            session: Session::Studio(d),
                            ..
                        }) = this.skin_trial.as_mut()
                        {
                            d.editor.select(index);
                            cx.notify();
                        }
                    })),
            )
        };
        let name = match target.title.as_str() {
            "skin-workspace" | "original-workspace" => self.t("文件区", "Files"),
            "skin-sidebar" => self.t("侧栏", "Sidebar"),
            "skin-tabs" => self.t("标签栏", "Tabs"),
            "skin-header" | "original-titlebar" => self.t("标题栏", "Title bar"),
            "scene-drawer" => self.t("导航抽屉", "Navigation drawer"),
            "window-drag-handle" => self.t("窗口拖动区", "Drag handle"),
            _ => target.title.clone(),
        };
        let source = target.title.clone();
        let note = self.material_note(target, editor.feedback.begin_frame());
        strip()
            .gap_1()
            .child(go(false))
            .child(
                div()
                    .max_w(px(210.))
                    .truncate()
                    .text_size(px(14.))
                    .child(name)
                    .id("studio-target-name")
                    .tooltip(move |w, cx| {
                        gpui_kit::component::tooltip::Tooltip::new(source.clone()).build(w, cx)
                    }),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(format!("{}/{}", editor.index + 1, count)),
            )
            .child(go(true))
            .child(probe(
                "studio-material-status",
                div()
                    .text_sm()
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(note),
            ))
            .into_any_element()
    }

    pub(super) fn studio_material(&self, draft: &Draft, cx: &Context<Self>) -> AnyElement {
        let Some(target) = draft.editor.list.get(draft.editor.index) else {
            return div().into_any_element();
        };
        let kind = target.kind();
        let mut row = strip().gap_1();
        for (id, value, title) in [
            ("studio-solid", Material::Solid, self.t("普通", "Plain")),
            (
                "studio-surface",
                Material::Surface,
                self.t("壁纸", "Surface"),
            ),
            ("studio-glass", Material::Glass, self.t("玻璃", "Glass")),
            (
                "studio-control-glass",
                Material::ControlGlass,
                self.t("控件玻璃", "Control glass"),
            ),
        ] {
            row = row.child(probe(
                id,
                button(id, title, kind == value)
                    .disabled(target.style.gradient.is_some() && value != Material::Solid)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.studio_edit_style(Change::Material(value), cx)
                    })),
            ));
        }
        let radius = target.radius();
        let step = |up: bool| {
            let (id, symbol, label, next) = if up {
                (
                    "studio-round-up",
                    "add",
                    self.t("增大圆角", "Increase radius"),
                    radius.saturating_add(2).min(128),
                )
            } else {
                (
                    "studio-round-down",
                    "remove",
                    self.t("减小圆角", "Decrease radius"),
                    radius.saturating_sub(2),
                )
            };
            probe(
                id,
                IconButton::new(id, icon(symbol), label)
                    .button_size(ButtonSize::Small)
                    .disabled(next == radius)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.studio_edit_style(Change::Radius(next), cx)
                    })),
            )
        };
        let label = |s: String| {
            div()
                .ml_2()
                .text_sm()
                .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(s)
        };
        let paint = Paint {
            tokens: crate::theme::tokens(),
            scale: 1.,
            navigation: Some(self.navigation_tokens()),
            inspector: Some(self.inspector_tokens()),
        };
        let foreground = paint.color(target.style.foreground.as_deref().unwrap_or("$text"));
        let mut swatches = strip().gap_1().child(label(self.t("底色", "Base")));
        let bg = target.style.background.as_deref().unwrap_or(match kind {
            Material::Solid => "transparent",
            Material::ControlGlass => "$block",
            _ => "$panel",
        });
        for (i, (key, title)) in [
            ("$panel", self.t("面板", "Panel")),
            ("$block", self.t("区块", "Block")),
            ("$workspace", self.t("工作区", "Workspace")),
            ("$navigation", self.t("导航", "Navigation")),
            ("$inspector", self.t("详情", "Inspector")),
            ("$selected", self.t("选中", "Selection")),
        ]
        .into_iter()
        .enumerate()
        {
            let id = ("studio-base", i);
            let active = bg == key;
            let allowed = readable(foreground, paint.color(key));
            let mut name = format!("{title} · {key}");
            if !allowed {
                name.push_str(&self.t("（与当前文字对比度过低）", " (too little text contrast)"));
            }
            let control = div()
                .id(id)
                .size(px(28.))
                .rounded_full()
                .when(allowed, |d| d.cursor_pointer())
                .when(!allowed, |d| d.opacity(0.38))
                .flex()
                .items_center()
                .justify_center()
                .border_2()
                .border_color(color(if active {
                    ColorRole::PRIMARY
                } else {
                    ColorRole::OUTLINE_VARIANT
                }))
                .role(accesskit::Role::Button)
                .aria_label(name.clone())
                .aria_selected(active)
                .child(div().size(px(18.)).rounded_full().bg(paint.color(key)))
                .tooltip(move |w, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(name.clone()).build(w, cx)
                })
                .when(allowed, |d| {
                    d.focusable()
                        .tab_stop(true)
                        .focus_visible(|d| d.border_color(color(ColorRole::PRIMARY)))
                        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                this.studio_edit_style(Change::Background(key), cx);
                                cx.stop_propagation();
                            }
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.studio_edit_style(Change::Background(key), cx)
                        }))
                });
            swatches = swatches.child(probe(id, control));
        }
        row.child(
            strip()
                .gap_1()
                .child(label(self.t("圆角", "Radius")))
                .child(step(false))
                .child(
                    div()
                        .w(px(50.))
                        .text_center()
                        .text_sm()
                        .child(format!("{radius} dp")),
                )
                .child(step(true)),
        )
        .child(swatches)
        .child(probe(
            "studio-inherit",
            button("studio-inherit", self.t("清除覆盖", "Inherit"), false)
                .disabled(!target.can_clear)
                .on_click(
                    cx.listener(|this, _, _, cx| this.studio_edit_style(Change::Inherit, cx)),
                ),
        ))
        .into_any_element()
    }
}
