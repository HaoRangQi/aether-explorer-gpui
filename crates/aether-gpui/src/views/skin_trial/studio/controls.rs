use super::*;
use crate::views::dialogs::DialogButtonLabel;

pub(super) fn strip() -> Div {
    div().flex().items_center().min_w_0().gap_2().flex_wrap()
}
pub(super) fn button(id: &'static str, title: String, active: bool) -> MaterialButton {
    MaterialButton::new(id)
        .labeled(title)
        .button_size(ButtonSize::Small)
        .variant(if active {
            ButtonVariant::Tonal
        } else {
            ButtonVariant::Text
        })
        .aria_selected(active)
}
impl Explorer {
    pub(in crate::views::skin_trial) fn studio_bar(
        &self,
        trial: &SkinTrial,
        draft: &Draft,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = self.input("skin-draft-name", cx);
        let invalid = name.trim().is_empty()
            || name.trim().len() > 100
            || name.trim().chars().any(char::is_control);
        let locked = invalid || trial.error.is_some() || self.settings_edit_in_progress();
        let mut top = strip().child(icon("tune")).child(probe(
            "studio-name",
            div().min_w(px(164.)).max_w(px(340.)).flex_1().child(
                TextField::new("studio-name", &self.form["skin-draft-name"])
                    .outlined()
                    .density(TextFieldDensity::Compact)
                    .label(self.t("新皮肤名称", "New skin name"))
                    .w_full(),
            ),
        ));
        for (id, symbol, title, redo, disabled) in [
            (
                "studio-undo",
                "undo",
                self.t("撤销调整", "Undo edit"),
                false,
                draft.undo.is_empty(),
            ),
            (
                "studio-redo",
                "redo",
                self.t("重做调整", "Redo edit"),
                true,
                draft.redo.is_empty(),
            ),
        ] {
            top = top.child(probe(
                id,
                IconButton::new(id, icon(symbol), title)
                    .button_size(ButtonSize::Small)
                    .disabled(disabled)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.studio_change(|d| d.history(redo), cx)
                    })),
            ));
        }
        top = top
            .child(div().flex_1())
            .child(probe(
                "studio-export",
                button("studio-export", self.t("导出 JSON", "Export JSON"), false)
                    .icon(icon("download"))
                    .disabled(locked)
                    .on_click(cx.listener(|this, _, _, cx| this.save_studio(false, cx))),
            ))
            .child(probe(
                "skin-trial-cancel",
                button(
                    "skin-trial-cancel",
                    self.t("取消预览", "Cancel preview"),
                    false,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.finish_skin_trial(false, cx);
                    this.focus.focus(window, cx);
                })),
            ))
            .child(probe(
                "skin-trial-apply",
                button(
                    "skin-trial-apply",
                    self.t("安装并应用", "Install and apply"),
                    true,
                )
                .variant(ButtonVariant::Filled)
                .disabled(locked)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.save_studio(true, cx);
                    this.focus.focus(window, cx);
                })),
            ));
        let mut options = strip().gap_1();
        for (id, section, title) in [
            (
                "studio-frame",
                Section::Structure,
                self.t("结构", "Structure"),
            ),
            ("studio-geometry", Section::Geometry, self.t("尺寸", "Size")),
            ("studio-color", Section::Palette, self.t("配色", "Colors")),
            (
                "studio-component",
                Section::Component,
                self.t("组件", "Components"),
            ),
        ] {
            options = options.child(probe(
                id,
                button(id, title, draft.section == section).on_click(
                    cx.listener(move |this, _, _, cx| this.studio_tab(section, None, cx)),
                ),
            ));
        }
        options = options
            .child(
                div()
                    .mx_2()
                    .w(px(1.))
                    .h(px(20.))
                    .bg(color(ColorRole::OUTLINE_VARIANT)),
            )
            .child(match draft.section {
                Section::Structure => self.studio_frame(draft, cx),
                Section::Geometry => self.studio_geometry(draft, cx),
                Section::Palette => self.studio_palette(draft, cx),
                Section::Component => self.studio_target(draft, cx),
            });
        let error = if invalid {
            Some(self.t(
                "请填写皮肤名称（最多 100 字节）。",
                "Enter a name up to 100 bytes.",
            ))
        } else {
            trial.error.clone()
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .px_4()
            .py_3()
            .bg(color(ColorRole::SURFACE_CONTAINER))
            .border_t_1()
            .border_color(color(ColorRole::OUTLINE_VARIANT))
            .child(top)
            .child(options)
            .when(draft.section == Section::Component, |v| {
                v.child(self.studio_material(draft, cx))
            })
            .when_some(error, |v, e| {
                v.child(div().text_sm().text_color(color(ColorRole::ERROR)).child(e))
            })
            .into_any_element()
    }
    fn studio_frame(&self, draft: &Draft, cx: &Context<Self>) -> AnyElement {
        let index = draft
            .templates
            .iter()
            .position(|p| p.id == draft.current.template)
            .unwrap_or(0);
        let count = draft.templates.len();
        let go = |next: bool| {
            let (id, symbol, title) = if next {
                (
                    "studio-next",
                    "chevron_right",
                    self.t("下个结构", "Next layout"),
                )
            } else {
                (
                    "studio-prev",
                    "chevron_left",
                    self.t("上个结构", "Previous layout"),
                )
            };
            let i = if next {
                (index + 1) % count
            } else {
                (index + count - 1) % count
            };
            probe(
                id,
                IconButton::new(id, icon(symbol), title)
                    .button_size(ButtonSize::Small)
                    .disabled(count <= 1)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.studio_change(
                            |d| {
                                let p = d.templates[i].clone();
                                d.edit(|v| v.frame(&p));
                            },
                            cx,
                        )
                    })),
            )
        };
        strip()
            .child(go(false))
            .child(
                div()
                    .min_w(px(96.))
                    .max_w(px(196.))
                    .truncate()
                    .text_center()
                    .text_size(px(14.))
                    .child(format!(
                        "{}  ·  {}/{}",
                        draft.templates[index].name,
                        index + 1,
                        count
                    )),
            )
            .child(go(true))
            .when(draft.current.clone().mirror(), |v| {
                v.child(probe(
                    "studio-mirror",
                    button(
                        "studio-mirror",
                        if draft.current.skin.ui.is_some() {
                            self.t("侧栏换边", "Swap sidebar")
                        } else {
                            self.t("主栏换边", "Swap main pane")
                        },
                        false,
                    )
                    .icon(icon("swap_horiz"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.studio_change(
                            |d| {
                                d.edit(|v| {
                                    v.mirror();
                                })
                            },
                            cx,
                        )
                    })),
                ))
            })
            .into_any_element()
    }
    fn studio_geometry(&self, draft: &Draft, cx: &Context<Self>) -> AnyElement {
        let mut line = strip().gap_1();
        for (id, measure, title) in [
            ("studio-rail", Measure::Rail, self.t("侧栏宽", "Sidebar")),
            (
                "studio-height",
                Measure::Height,
                self.t("行高", "Row height"),
            ),
            ("studio-radius", Measure::Corners, self.t("圆角", "Corners")),
            ("studio-gap", Measure::Gap, self.t("栏间距", "Pane gap")),
            ("studio-grid", Measure::Grid, self.t("网格宽", "Grid width")),
        ] {
            line = line.child(probe(
                id,
                button(id, title, measure == draft.measure).on_click(cx.listener(
                    move |this, _, _, cx| this.studio_tab(Section::Geometry, Some(measure), cx),
                )),
            ));
        }
        let m = draft.measure;
        let height = match self.settings.string("listDensity") {
            "ultra" => 28,
            "compact" => 36,
            "relaxed" => 56,
            _ => 40,
        };
        let grid = (self.grid_geometry().0 / self.file_zoom_factor_for(self.tab().active_pane()))
            .round() as u16;
        let value = m.value(&draft.current.skin, height, grid);
        let (min, max, step) = m.limits();
        let stepper = |increase: bool| {
            let (id, symbol, title, next) = if increase {
                (
                    "studio-up",
                    "add",
                    self.t("增大", "Increase"),
                    value.saturating_add(step).min(max),
                )
            } else {
                (
                    "studio-down",
                    "remove",
                    self.t("减小", "Decrease"),
                    value.saturating_sub(step).max(min),
                )
            };
            probe(
                id,
                IconButton::new(id, icon(symbol), title)
                    .button_size(ButtonSize::Small)
                    .disabled(value == next)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.studio_change(|d| d.edit(|v| m.set(&mut v.skin, next)), cx)
                    })),
            )
        };
        line.child(
            strip()
                .gap_1()
                .child(stepper(false))
                .child(
                    div()
                        .text_center()
                        .text_size(px(14.))
                        .w(px(54.))
                        .child(format!("{value} dp")),
                )
                .child(stepper(true)),
        )
        .into_any_element()
    }
    fn studio_palette(&self, draft: &Draft, cx: &Context<Self>) -> AnyElement {
        let skin = &draft.current.skin;
        let mut line = strip().child(probe(
            "studio-theme",
            button(
                "studio-theme",
                self.t("跟随主题", "Use theme"),
                draft.current.follow_theme || skin.light.is_none(),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.studio_change(
                    |d| {
                        d.edit(|v| {
                            v.skin.light = None;
                            v.skin.dark = None;
                            v.follow_theme = true;
                        })
                    },
                    cx,
                )
            })),
        ));
        for (i, p) in draft.templates.iter().enumerate() {
            let colors = &p.contributes.skin;
            let Some(palette) = (if self.dark {
                colors.dark.as_ref()
            } else {
                colors.light.as_ref()
            }) else {
                continue;
            };
            let Some(seed) = crate::theme::parse_rgba(&palette.seed) else {
                continue;
            };
            let id = ("studio-swatch", i);
            let active = !draft.current.follow_theme
                && skin.light == colors.light
                && skin.dark == colors.dark;
            let name = p.name.clone();
            let control = div()
                .id(id)
                .size(px(30.))
                .rounded_full()
                .cursor_pointer()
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
                .focusable()
                .tab_stop(true)
                .focus_visible(|d| d.border_color(color(ColorRole::PRIMARY)))
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                        this.studio_swatch(i, cx);
                        cx.stop_propagation();
                    }
                }))
                .child(div().size(px(20.)).rounded_full().bg(seed))
                .tooltip(move |w, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(name.clone()).build(w, cx)
                })
                .on_click(cx.listener(move |this, _, _, cx| this.studio_swatch(i, cx)));
            line = line.child(probe(id, control));
            if active {
                line = line.child(
                    div()
                        .text_size(px(13.))
                        .max_w(px(120.))
                        .truncate()
                        .child(p.name.clone()),
                );
            }
        }
        line.into_any_element()
    }
    fn studio_swatch(&mut self, i: usize, cx: &mut Context<Self>) {
        self.studio_change(
            |d| {
                let p = d.templates[i].clone();
                d.edit(|v| v.colors(&p));
            },
            cx,
        );
    }
}
