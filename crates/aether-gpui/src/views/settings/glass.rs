use super::*;
use crate::views::glass::{GlassBackend, GlassReason};
use aether_core::material_plugins::{MaterialRegistry, MaterialSource};

fn status_text(reason: Option<GlassReason>, backend: GlassBackend) -> (&'static str, &'static str) {
    match reason {
        Some(GlassReason::Disabled) => ("已关闭", "Off"),
        Some(GlassReason::ReduceTransparency) => (
            "系统已减少透明度，当前使用实体材质。",
            "Reduce Transparency is on. Using a solid surface.",
        ),
        Some(GlassReason::IncreaseContrast) => (
            "系统已启用高对比度，当前使用实体材质。",
            "High Contrast is on. Using a solid surface.",
        ),
        Some(GlassReason::NativeUnsupported) => (
            "此系统不支持原生 Liquid Glass，请选择壁纸折射。",
            "Native Liquid Glass is unavailable on this system. Choose wallpaper refraction.",
        ),
        Some(GlassReason::NativeFailed) => (
            "原生材质未能启用，当前使用实体材质。",
            "Native glass could not start. Using a solid surface.",
        ),
        Some(GlassReason::MissingWallpaper) => (
            "请在下方选择壁纸，作为折射背景。",
            "Choose a wallpaper below as the refraction background.",
        ),
        Some(GlassReason::Loading) => (
            "正在准备壁纸玻璃，当前使用实体材质。",
            "Preparing wallpaper glass. Using a solid surface for now.",
        ),
        Some(GlassReason::ImageFailed) => (
            "壁纸读取失败，请重新选择壁纸。",
            "Wallpaper could not be loaded. Choose the wallpaper again.",
        ),
        Some(GlassReason::OverBudget) => (
            "此窗口超出玻璃内存预算，当前使用实体材质。",
            "Glass exceeds this window's memory budget. Using a solid surface.",
        ),
        Some(GlassReason::Readability) => (
            "当前配色无法保证文字对比度，已回退到实体材质。",
            "The current colors cannot preserve text contrast. Using a solid surface.",
        ),
        None if backend == GlassBackend::Native => {
            ("Liquid Glass 已启用。", "Liquid Glass is active.")
        }
        None => ("壁纸折射已启用。", "Wallpaper refraction is active."),
    }
}

impl Explorer {
    pub(super) fn render_glass_controls(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let registry = MaterialRegistry::from_settings(&self.settings);
        let selected = if self.settings.liquid_glass_source() == "wallpaper" {
            MaterialSource::Wallpaper
        } else {
            MaterialSource::Native
        };
        let wallpaper =
            selected == MaterialSource::Wallpaper && registry.is_source_installed(selected);
        let decision = self.glass_decision();
        let (zh, en) = if !registry.is_source_installed(selected) {
            (
                "当前材质尚未安装，请选择已安装的材质。",
                "This material is not installed. Choose an installed material.",
            )
        } else if !registry.is_source_enabled(selected) {
            (
                "此材质插件已停用，请先在插件中启用；外观参数已保留。",
                "This material plugin is disabled. Enable it in Plugins; appearance preferences are preserved.",
            )
        } else if selected == MaterialSource::Wallpaper && !self.settings.bool("wallpaperEnabled") {
            (
                "壁纸已关闭，请在下方启用壁纸以恢复折射。",
                "Wallpaper is off. Enable it below to restore refraction.",
            )
        } else {
            status_text(decision.reason, decision.effective)
        };
        let mut controls = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.setting_switch(
                "enableLiquidGlass",
                "Liquid Glass",
                "为透明背景启用原生玻璃或壁纸折射",
                cx,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(
                        [
                            (MaterialSource::Native, "原生玻璃", "Native glass"),
                            (
                                MaterialSource::Wallpaper,
                                "壁纸折射",
                                "Wallpaper refraction",
                            ),
                        ]
                        .into_iter()
                        .filter(|(source, _, _)| registry.is_source_installed(*source))
                        .map(|(source, zh, en)| {
                            let value = source.id();
                            MaterialButton::new(format!("settings-glass-source-{value}"))
                                .variant(ButtonVariant::Tonal)
                                .tone(ButtonTone::Neutral)
                                .toggle(true)
                                .selected(self.settings.liquid_glass_source() == value)
                                .disabled(!registry.is_source_enabled(source))
                                .child(self.t(zh, en))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.set_setting("liquidGlassSource", value.into(), cx)
                                }))
                                .map(|button| {
                                    crate::ui_test::probe(
                                        format!("settings-glass-source-{value}"),
                                        button,
                                    )
                                })
                        }),
                    )
                    .map(|row| self.setting_anchor("liquidGlassSource", row)),
            )
            .child(crate::ui_test::probe(
                "settings-glass-status",
                div()
                    .id("settings-glass-status")
                    .role(accesskit::Role::Label)
                    .aria_label(self.t(zh, en))
                    .text_size(crate::theme::text_size(13.))
                    .text_color(color(ColorRole::ON_SURFACE_VARIANT))
                    .child(self.t(zh, en)),
            ));
        if wallpaper {
            controls = controls.child(Self::settings_connected_rows().child(self.setting_slider(
                "liquidGlassRange",
                "折射范围",
                window,
                cx,
            )));
        }
        controls = controls.child(Self::settings_connected_rows().child(self.setting_slider("transparency", "表面不透明度", window, cx)))
            .child(self.setting_switch("liquidGlassAutoContrast", "自动增强文字对比度", "需要时增加壁纸玻璃底色，提高文字可读性", cx))
            .child(div().text_size(crate::theme::text_size(12.)).text_color(color(ColorRole::ON_SURFACE_VARIANT))
                .child(self.t("0% 不添加底色，100% 不透明。文件区等背景可在高级颜色中单独调整。", "0% adds no tint; 100% is opaque. Adjust individual backgrounds in Advanced colors.")));
        controls.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn every_fallback_has_actionable_localized_status() {
        for reason in [
            GlassReason::Disabled,
            GlassReason::ReduceTransparency,
            GlassReason::IncreaseContrast,
            GlassReason::NativeUnsupported,
            GlassReason::NativeFailed,
            GlassReason::MissingWallpaper,
            GlassReason::Loading,
            GlassReason::ImageFailed,
            GlassReason::OverBudget,
            GlassReason::Readability,
        ] {
            let (zh, en) = status_text(Some(reason), GlassBackend::Solid);
            assert!(!zh.is_empty() && en.is_ascii() && !en.is_empty());
        }
        assert!(
            status_text(None, GlassBackend::WallpaperLens)
                .1
                .contains("Wallpaper")
        );
        assert_eq!(
            status_text(None, GlassBackend::Native),
            ("Liquid Glass 已启用。", "Liquid Glass is active.")
        );
    }
}
