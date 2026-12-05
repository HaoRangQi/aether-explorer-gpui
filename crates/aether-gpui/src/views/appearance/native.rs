use super::Explorer;
#[cfg(feature = "visual-test")]
use super::VisualAssets;
use crate::views::glass::{GlassBackend, GlassDecision, GlassInputs, GlassSource, resolve_glass};
use aether_platform_macos::appearance::{
    WindowAppearance as NativeAppearance, WindowEffects, WindowMaterial,
};
use gpui_kit::{prelude::*, *};
use raw_window_handle::RawWindowHandle;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeRevision {
    mode: String,
    requested: GlassBackend,
    system: u64,
}

impl Explorer {
    fn initialize_native_effects(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        if self.assets.effects.is_some() {
            return true;
        }
        let Ok(RawWindowHandle::AppKit(handle)) =
            raw_window_handle::HasWindowHandle::window_handle(window).map(|handle| handle.as_raw())
        else {
            return false;
        };
        // GPUI 持有 NSView；唯一 owner 在任何背景 setter 前捕获初态，并随 Explorer 释放。
        match unsafe { WindowEffects::from_view(handle.ns_view.as_ptr()) } {
            Ok(effects) => {
                self.assets.native_supported =
                    effects.supports_material(WindowMaterial::LiquidGlass);
                self.observe_native_accessibility(effects.subscribe_accessibility(), window, cx);
                self.assets.effects = Some(effects);
                true
            }
            Err(error) => {
                self.assets.native_reason = Some(crate::i18n::display_error(error));
                false
            }
        }
    }

    fn observe_native_accessibility(
        &self,
        mut changes: tokio::sync::watch::Receiver<u64>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let handle = window.window_handle();
        // AppKit 只发 revision；弱实体在原 UI 调度中消费，避免通知回调重入 Explorer。
        cx.spawn(async move |this, cx| {
            while changes.changed().await.is_ok() {
                changes.borrow_and_update();
                if !matches!(
                    handle.update(cx, |_, window, cx| {
                        this.update(cx, |this, cx| {
                            this.update_window_effects(window, cx);
                            window.refresh();
                            cx.notify();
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
        if !self.initialize_native_effects(window, cx) {
            self.assets.native_applied = false;
            self.assets.native_supported = false;
            window.set_background_appearance(WindowBackgroundAppearance::Opaque);
            self.sync_native_root_surface(window, cx);
            return;
        }
        let revision = NativeRevision {
            mode: self.settings.string("mode").to_owned(),
            requested: self.glass_decision().requested,
            system: self.assets.effects.as_ref().unwrap().system_revision(),
        };
        if self.assets.native_revision.as_ref() == Some(&revision) {
            return;
        }
        // 先同步 renderer，再由 AppKit owner 完成 apply 或精确恢复。
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        self.assets.native_applied = false;
        let effects = self.assets.effects.as_mut().unwrap();
        let system = match effects.current_system_appearance() {
            Ok(system) => system,
            Err(error) => {
                let _ = effects.apply(WindowMaterial::Solid, NativeAppearance::System);
                self.assets.native_reason = Some(crate::i18n::display_error(error));
                self.assets.native_revision = Some(revision);
                self.sync_native_root_surface(window, cx);
                return;
            }
        };
        self.assets.reduced_motion = system.reduce_motion;
        self.assets.glass_policy = crate::views::glass::GlassSystemPolicy {
            reduce_transparency: system.reduce_transparency,
            increase_contrast: system.increase_contrast,
            reduce_motion: system.reduce_motion,
        };
        if cx.reduce_motion() != system.reduce_motion {
            cx.defer(move |cx| cx.set_reduce_motion(system.reduce_motion));
        }
        let material = if revision.requested == GlassBackend::Native {
            WindowMaterial::LiquidGlass
        } else {
            WindowMaterial::Solid
        };
        let appearance = match revision.mode.as_str() {
            "dark" => NativeAppearance::Dark,
            "light" => NativeAppearance::Light,
            _ => NativeAppearance::System,
        };
        match effects.apply(material, appearance) {
            Ok(status) => {
                self.assets.native_applied = status.applied;
                self.assets.native_reason = status.reason.as_ref().map(crate::i18n::app_error);
                if status.applied {
                    window.set_background_appearance(WindowBackgroundAppearance::Transparent);
                }
            }
            Err(error) => self.assets.native_reason = Some(crate::i18n::display_error(error)),
        }
        self.assets.native_revision = Some(revision);
        self.sync_native_root_surface(window, cx);
    }

    fn sync_native_root_surface(&self, window: &Window, cx: &mut Context<Self>) {
        let clear = self.glass_decision().effective == GlassBackend::Native;
        let handle = window.window_handle();
        // 仅原生材质有效时撤去组件 Root 底色；Solid 保留原有壁纸合成。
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
        resolve_glass(GlassInputs {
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
            wallpaper_phase: self.assets.glass.phase(),
        })
    }
}

#[cfg(feature = "visual-test")]
impl VisualAssets {
    pub(crate) fn native_set_effect_hidden(&self, hidden: bool) {
        self.effects
            .as_ref()
            .expect("production native owner")
            .testing_set_effect_hidden(hidden);
    }
    pub(crate) fn native_drop_owner(&mut self) {
        self.effects = None;
        self.native_revision = None;
        self.native_applied = false;
    }
    pub(crate) fn native_observer(
        &self,
    ) -> aether_platform_macos::appearance::testing::ObserverProbe {
        self.effects
            .as_ref()
            .expect("production native owner")
            .testing_observer()
    }
    pub(crate) fn native_snapshot(
        &self,
    ) -> Option<aether_platform_macos::appearance::testing::NativeSnapshot> {
        self.effects.as_ref().map(WindowEffects::testing_snapshot)
    }
    pub(crate) fn native_fail_next(
        &mut self,
        failure: aether_platform_macos::appearance::testing::FailurePoint,
    ) {
        self.effects
            .as_mut()
            .expect("production native owner")
            .testing_fail_next(failure);
    }
}
