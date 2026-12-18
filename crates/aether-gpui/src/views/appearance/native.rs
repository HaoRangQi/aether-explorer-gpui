use super::Explorer;
use crate::views::glass::{
    GlassBackend, GlassDecision, GlassInputs, GlassSource, GlassSystemPolicy, resolve_glass,
};
use aether_core::material_plugins::{MaterialRegistry, MaterialSource, NativeEffect, NativeStyle};
use aether_platform::appearance::{
    WindowAppearance as NativeAppearance, WindowEffects, WindowMaterial,
};
use gpui_kit::{prelude::*, *};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeRevision {
    style: Option<NativeStyle>,
    mode: String,
    requested: GlassBackend,
    policy: GlassSystemPolicy,
    dark: bool,
}

impl Explorer {
    fn initialize_native_effects(&mut self, window: &Window) -> bool {
        if self.assets.effects.is_some() {
            return true;
        }
        let Some(handle) = crate::views::native_handle::view(window) else {
            return false;
        };
        // 平台 owner 先捕获当前窗口状态，随后才允许调整 GPUI 背景。
        match unsafe { WindowEffects::from_view(handle) } {
            Ok(effects) => {
                self.assets.effects = Some(effects);
                true
            }
            Err(error) => {
                self.assets.native_reason = Some(crate::i18n::display_error(error));
                false
            }
        }
    }

    /// 无障碍偏好不一定产生主题事件；弱窗口轮询只在可见且启用时读取。
    pub(crate) fn observe_glass_system_policy(&self, window: &Window, cx: &mut Context<Self>) {
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(1))
                    .await;
                if !matches!(
                    handle.update(cx, |_, window, cx| {
                        this.update(cx, |this, cx| {
                            if window.is_visible()
                                && (this.glass_decision().requested != GlassBackend::Solid
                                    || this.assets.materials.toolbar_style().is_some())
                            {
                                let before = this.assets.native_revision.clone();
                                this.update_window_effects(window, cx);
                                if before != this.assets.native_revision {
                                    window.refresh();
                                    cx.notify();
                                }
                            }
                        })
                    }),
                    Ok(Ok(()))
                ) {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn update_window_effects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (policy, dark) = match aether_platform::appearance::system_appearance() {
            Ok(system) => (
                GlassSystemPolicy {
                    reduce_transparency: system.reduce_transparency,
                    increase_contrast: system.increase_contrast,
                    reduce_motion: system.reduce_motion,
                },
                system.dark,
            ),
            Err(error) => {
                self.assets.native_reason = Some(crate::i18n::display_error(error));
                // 未取得策略时保持实体底，避免越过用户的无障碍偏好。
                (
                    GlassSystemPolicy {
                        reduce_transparency: true,
                        ..Default::default()
                    },
                    self.dark,
                )
            }
        };
        self.assets.glass_policy = policy;
        self.assets.reduced_motion = policy.reduce_motion;
        if cx.reduce_motion() != policy.reduce_motion {
            cx.defer(move |cx| cx.set_reduce_motion(policy.reduce_motion));
        }
        let requested = self.glass_decision().requested;
        let permitted = !policy.reduce_transparency && !policy.increase_contrast;
        if !permitted || requested == GlassBackend::Solid {
            self.clear_style_behavior();
        }
        let revision = NativeRevision {
            style: if requested == GlassBackend::Native && permitted {
                self.resolved_native_style(cx)
            } else {
                None
            },
            mode: self.settings.string("mode").to_owned(),
            requested,
            policy,
            dark,
        };
        if self.assets.native_revision.as_ref() == Some(&revision) {
            return;
        }
        let initialized = self.initialize_native_effects(window);
        self.assets.native_applied = false;
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        if initialized {
            let native = revision.requested == GlassBackend::Native
                && !policy.reduce_transparency
                && !policy.increase_contrast;
            let material = if native {
                match revision.style {
                    Some(NativeStyle {
                        effect: NativeEffect::Blur,
                        ..
                    }) => WindowMaterial::Blur,
                    Some(style) => WindowMaterial::Glass {
                        clear: style.effect == NativeEffect::Clear,
                        radius: style.radius,
                    },
                    None => WindowMaterial::LiquidGlass,
                }
            } else {
                WindowMaterial::Solid
            };
            let appearance = match revision.mode.as_str() {
                "dark" => NativeAppearance::Dark,
                "light" => NativeAppearance::Light,
                _ => NativeAppearance::System,
            };
            match self
                .assets
                .effects
                .as_mut()
                .unwrap()
                .apply(material, appearance)
            {
                Ok(status) => {
                    if native {
                        self.assets.native_supported = status.supported;
                    }
                    self.assets.native_applied = native && status.applied;
                    self.assets.native_reason = status.reason.as_ref().map(crate::i18n::app_error);
                    if self.assets.native_applied {
                        window.set_background_appearance(WindowBackgroundAppearance::Transparent);
                    }
                }
                Err(error) => {
                    self.assets.native_reason = Some(crate::i18n::display_error(error));
                    // apply 失败也必须撤掉先前的原生材质。
                    let _ = self
                        .assets
                        .effects
                        .as_mut()
                        .unwrap()
                        .apply(WindowMaterial::Solid, appearance);
                }
            }
        } else {
            self.assets.native_supported = false;
        }
        self.assets.native_revision = Some(revision);
        self.sync_native_root_surface(window, cx);
    }

    fn sync_native_root_surface(&self, window: &Window, cx: &mut Context<Self>) {
        let clear = self.glass_decision().effective == GlassBackend::Native;
        let handle = window.window_handle();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                gpui_kit::base::Root::update(window, cx, |root, _, cx| {
                    let background = clear.then(|| rgba(0x00000000).into());
                    if root.style().background != background {
                        root.style().background = background;
                        cx.notify();
                    }
                });
            });
        });
    }

    pub(crate) fn glass_decision(&self) -> GlassDecision {
        configured_glass(
            &self.settings,
            &self.assets.materials,
            GlassInputs {
                enabled: self.settings.bool("enableLiquidGlass"),
                source: if self.settings.liquid_glass_source() == "wallpaper" {
                    GlassSource::Wallpaper
                } else {
                    GlassSource::Native
                },
                policy: self.assets.glass_policy,
                native_supported: self.assets.native_supported,
                native_applied: self.assets.native_applied,
                wallpaper_present: !self.settings.string("wallpaperUrl").is_empty(),
                wallpaper_phase: if self.assets.wallpaper_failed {
                    crate::views::glass::WallpaperPhase::ImageFailed
                } else {
                    self.assets.glass.phase()
                },
            },
        )
    }

    pub(crate) fn material_glass_available(&self) -> bool {
        self.assets
            .materials
            .selected_window_enabled(&self.settings)
    }
}

fn configured_glass(
    settings: &aether_core::Settings,
    materials: &MaterialRegistry,
    mut input: GlassInputs,
) -> GlassDecision {
    input.enabled &= materials.is_source_enabled(match input.source {
        GlassSource::Native => MaterialSource::Native,
        GlassSource::Wallpaper => MaterialSource::Wallpaper,
    }) && (input.source != GlassSource::Wallpaper
        || settings.bool("wallpaperEnabled"));
    resolve_glass(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn configured_glass(settings: &aether_core::Settings, input: GlassInputs) -> GlassDecision {
        super::configured_glass(settings, &MaterialRegistry::from_settings(settings), input)
    }
    use crate::views::glass::WallpaperPhase;
    use aether_core::{
        Settings,
        material_plugins::{MaterialPackage, MaterialRegistry, MaterialSource},
    };
    use serde_json::json;

    fn inputs(source: MaterialSource) -> GlassInputs {
        GlassInputs {
            enabled: true,
            source: match source {
                MaterialSource::Native => GlassSource::Native,
                MaterialSource::Wallpaper => GlassSource::Wallpaper,
                MaterialSource::Toolbar | MaterialSource::BackgroundPresets => {
                    unreachable!("not a window glass source")
                }
            },
            policy: GlassSystemPolicy::default(),
            native_supported: true,
            native_applied: true,
            wallpaper_present: true,
            wallpaper_phase: WallpaperPhase::Visible,
        }
    }

    #[::core::prelude::v1::test]
    fn material_provider_must_be_installed_and_enabled_before_real_decision_can_request_glass() {
        for (source, bytes, backend) in [
            (
                MaterialSource::Native,
                include_bytes!("../../../../../plugins/materials/native-glass.json").as_slice(),
                GlassBackend::Native,
            ),
            (
                MaterialSource::Wallpaper,
                include_bytes!("../../../../../plugins/materials/wallpaper-refraction.json")
                    .as_slice(),
                GlassBackend::WallpaperLens,
            ),
        ] {
            let mut settings = Settings::default();
            settings.set("enableLiquidGlass", json!(true)).unwrap();
            settings
                .set("liquidGlassSource", json!(source.id()))
                .unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).requested,
                GlassBackend::Solid
            );
            let package = MaterialPackage::parse(bytes).unwrap();
            let id = package.id.clone();
            let mut registry = MaterialRegistry::default();
            registry.install(package, true).unwrap();
            settings
                .set("materialPlugins", serde_json::to_value(&registry).unwrap())
                .unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).requested,
                backend
            );
            settings.set("wallpaperEnabled", json!(false)).unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).effective,
                if source == MaterialSource::Wallpaper {
                    GlassBackend::Solid
                } else {
                    backend
                }
            );
            settings.set("wallpaperEnabled", json!(true)).unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).effective,
                backend
            );
            registry.set_enabled(&id, false).unwrap();
            settings
                .set("materialPlugins", serde_json::to_value(&registry).unwrap())
                .unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).requested,
                GlassBackend::Solid
            );
            registry.set_enabled(&id, true).unwrap();
            settings
                .set("materialPlugins", serde_json::to_value(&registry).unwrap())
                .unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).effective,
                backend
            );
            let mut off = inputs(source);
            off.enabled = false;
            assert_eq!(
                configured_glass(&settings, off).requested,
                GlassBackend::Solid
            );
            let mut accessible = inputs(source);
            accessible.policy.reduce_transparency = true;
            assert_eq!(
                configured_glass(&settings, accessible).effective,
                GlassBackend::Solid
            );
            registry.set_enabled(&id, false).unwrap();
            settings
                .set("materialPlugins", serde_json::to_value(&registry).unwrap())
                .unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).requested,
                GlassBackend::Solid
            );
            registry.set_enabled(&id, true).unwrap();
            registry.uninstall(&id).unwrap();
            settings
                .set("materialPlugins", serde_json::to_value(&registry).unwrap())
                .unwrap();
            assert_eq!(
                configured_glass(&settings, inputs(source)).requested,
                GlassBackend::Solid
            );
            assert!(settings.bool("enableLiquidGlass"));
            assert_eq!(settings.liquid_glass_source(), source.id());
        }
    }

    #[::core::prelude::v1::test]
    fn toolbar_glass_does_not_claim_or_enable_a_window_glass_source() {
        let mut settings = Settings::default();
        settings.set("enableLiquidGlass", json!(true)).unwrap();
        settings.set("liquidGlassSource", json!("native")).unwrap();
        let package = MaterialPackage::parse(include_bytes!(
            "../../../../../plugins/materials/toolbar-glass.json"
        ))
        .unwrap();
        let mut registry = MaterialRegistry::default();
        registry.install(package, true).unwrap();
        settings
            .set("materialPlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();

        assert_eq!(
            configured_glass(&settings, inputs(MaterialSource::Native)).requested,
            GlassBackend::Solid
        );
        assert!(registry.is_source_enabled(MaterialSource::Toolbar));
        assert!(!registry.is_source_enabled(MaterialSource::Native));
        assert!(!registry.is_source_enabled(MaterialSource::Wallpaper));
    }
}
