use super::{
    review::{muted, row},
    *,
};
use crate::{i18n::tr, state::ViewMode, ui_test::probe, views::icon};
use gpui_kit_material::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Quick {
    Layout,
    Hidden(bool),
    Plugins,
}

pub(super) struct Appearance {
    palette: crate::theme::WorkbenchTokens,
    size: f32,
    weight: f32,
}

impl Appearance {
    pub(super) fn render(&self) -> AnyElement {
        probe(
            "smart-appearance-sample",
            row()
                .py_3()
                .px_4()
                .rounded(px(12.))
                .bg(self.palette.panel)
                .text_color(self.palette.text)
                .child(icon("folder").size(px(22.)).color(self.palette.icon))
                .child(
                    div()
                        .text_size(px(self.size))
                        .font_weight(FontWeight(self.weight))
                        .child(tr("文稿")),
                ),
        )
    }
}

impl Explorer {
    // 在主线程一次性解析候选明暗槽，不写入当前工作台或每帧查询系统外观。
    pub(super) fn appearance_sample(
        &self,
        changes: &[aether_core::ai::SettingsDiff],
    ) -> aether_core::Result<Appearance> {
        let mut snapshot = self.settings.clone();
        for diff in changes {
            snapshot.set(&diff.key, diff.after.clone())?;
        }
        let dark = self.scheduled_dark_for(&snapshot);
        if self.dark != dark {
            snapshot.activate_theme_binding(dark)?;
        }
        let palette = match crate::theme::active_palette(&snapshot) {
            Some(palette) => crate::theme::preview_theme_tokens(&palette, dark, &snapshot),
            None => crate::theme::preview_tokens(crate::theme::seed(&snapshot), dark, &snapshot),
        };
        Ok(Appearance {
            palette,
            size: snapshot.number("fontSize") as f32,
            weight: snapshot.number("fontWeight") as f32,
        })
    }

    pub(crate) fn run_software_action(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(action) = self.ai_settings.quick else {
            return self.generate_ai_settings(cx);
        };
        self.close_dialog(window, cx);
        match action {
            Quick::Layout => {
                self.apply_pane_layout(
                    crate::state::pane_layout::PaneLayout::SideBySide,
                    window,
                    cx,
                );
                let tab = self.tab_mut();
                let active = tab.active_browser;
                for (index, mode) in tab
                    .visible_browsers()
                    .to_vec()
                    .into_iter()
                    .zip([ViewMode::List, ViewMode::Grid])
                {
                    tab.active_browser = index;
                    tab.set_mode(mode);
                }
                tab.active_browser = active;
                self.pointer.marquee = None;
            }
            Quick::Hidden(value) => self.set_setting("showHiddenFiles", value.into(), cx),
            Quick::Plugins => {
                self.page = crate::state::Page::Settings;
                self.settings_section = 8;
                self.clear_settings_search(window, cx);
                self.reload_code_plugins(cx);
            }
        }
        cx.notify();
    }

    pub(super) fn render_shortcuts(&self, cx: &mut Context<Self>) -> AnyElement {
        let hidden = self.settings.bool("showHiddenFiles");
        let choices = [
            (
                Quick::Layout,
                "smart-dual",
                "view_week",
                "左侧列表，右侧网格",
            ),
            (
                Quick::Hidden(!hidden),
                "smart-hidden",
                "visibility",
                if hidden {
                    "不显示隐藏文件"
                } else {
                    "显示隐藏文件"
                },
            ),
            (
                Quick::Plugins,
                "smart-plugins",
                "extension",
                "安装与管理插件",
            ),
        ];
        let chosen = self.ai_settings.quick;
        let mut content = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(muted().child(tr("本机快捷操作")))
            .child(row().flex_wrap().children(choices.into_iter().map(
                |(action, id, symbol, title)| {
                    let active = chosen == Some(action);
                    probe(
                        id,
                        MaterialButton::new(id)
                            .variant(if active {
                                ButtonVariant::Filled
                            } else {
                                ButtonVariant::Tonal
                            })
                            .aria_selected(active)
                            .button_size(ButtonSize::Small)
                            .icon(icon(symbol))
                            .labeled(tr(title))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.invalidate_ai();
                                this.ai_settings.quick = (!active).then_some(action);
                                cx.notify();
                            })),
                    )
                },
            )));
        if let Some(action) = chosen {
            let mut preview = row()
                .rounded(px(16.))
                .p_4()
                .bg(color(ColorRole::SURFACE_CONTAINER_LOW));
            preview = match action {
                Quick::Layout => preview.children(
                    [("view_list", "列表"), ("grid_view", "网格")]
                        .into_iter()
                        .map(|(symbol, title)| {
                            row()
                                .flex_1()
                                .justify_center()
                                .rounded(px(12.))
                                .bg(color(ColorRole::SURFACE_CONTAINER_HIGH))
                                .h(px(72.))
                                .child(icon(symbol).size(px(32.)).color(color(ColorRole::PRIMARY)))
                                .child(tr(title))
                        }),
                ),
                Quick::Hidden(show) => preview
                    .child(icon(if show { "visibility" } else { "visibility_off" }))
                    .child(tr("显示隐藏文件"))
                    .child(div().flex_1())
                    .child(tr(if show { "关闭" } else { "开启" }))
                    .child(icon("arrow_forward"))
                    .child(tr(if show { "开启" } else { "关闭" })),
                Quick::Plugins => preview
                    .child(icon("extension"))
                    .child(tr("打开插件管理，按原有流程审阅权限后再启用。")),
            };
            content = content
                .child(probe("smart-local-preview", preview))
                .child(muted().child(tr("仅在本机处理")));
        }
        content.into_any_element()
    }
}
