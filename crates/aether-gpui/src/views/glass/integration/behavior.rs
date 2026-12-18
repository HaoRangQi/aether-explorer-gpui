use super::Explorer;
use aether_core::{
    CancelToken,
    material_plugins::{MaterialSource, NativeEffect, NativeStyle, SurfaceGrade},
};
use aether_plugin_protocol::behavior::{Target, Value};
use aether_plugin_runtime::behavior::{Chain, Plan};
use gpui_kit::prelude::*;

pub(super) struct Pending(pub CancelToken);
impl Drop for Pending {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

#[derive(Default)]
pub(super) struct BehaviorUi {
    plan: Option<Plan>,
    chain: Option<Chain>,
    pending: Option<Pending>,
    key: Option<(bool, Value)>,
    result: Option<Value>,
    failed: bool,
}

impl Explorer {
    pub(super) fn refresh_behavior(&mut self) {
        let target = if self.settings.liquid_glass_source() == "wallpaper" {
            Target::SurfaceStyle
        } else {
            Target::WindowMaterial
        };
        let plan = Plan::resolve(&self.plugin_workbench.registry, target);
        let ui = &mut self.assets.glass_ui.behavior;
        if plan != ui.plan {
            *ui = BehaviorUi {
                plan,
                ..Default::default()
            };
        }
    }

    // UI 只读最新参数快照。拖动滑杆时沿用实例，至多一个在途调用，旧结果不发布。
    fn resolve_style(&mut self, input: Value, cx: &mut Context<Self>) -> Value {
        let ui = &mut self.assets.glass_ui.behavior;
        let Some(plan) = ui.plan.as_ref() else {
            return input;
        };
        let key = (self.dark, input);
        if ui.key == Some(key) {
            return ui.result.unwrap_or(input);
        }
        if ui.pending.is_some() {
            return input;
        }
        let plan = plan.clone();
        let token = CancelToken::new();
        ui.pending = Some(Pending(token.clone()));
        ui.failed = false;
        ui.key = Some(key);
        ui.result = None;
        let service = self.services.plugins.clone();
        let existing = ui.chain.take();
        let cancel = token.clone();
        let task = self
            .services
            .runtime
            .spawn_blocking(move || -> aether_core::Result<_> {
                let mut chain = match existing {
                    Some(chain) => chain,
                    None => service.open_behavior(&plan, || cancel.is_cancelled())?,
                };
                let value = chain.invoke(key.0, input, |style| style, || cancel.is_cancelled())?;
                Ok((chain, value))
            });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if token.is_cancelled() {
                    return;
                }
                let ui = &mut this.assets.glass_ui.behavior;
                ui.pending = None;
                match result {
                    Ok(Ok((chain, value))) => {
                        ui.chain = Some(chain);
                        ui.result = Some(value);
                    }
                    _ => ui.failed = true,
                }
                cx.notify();
            });
        })
        .detach();
        input
    }

    pub(crate) fn clear_style_behavior(&mut self) {
        let ui = &mut self.assets.glass_ui.behavior;
        if ui.key.is_some() {
            *ui = BehaviorUi {
                plan: ui.plan.take(),
                ..Default::default()
            };
        }
    }

    pub(crate) fn resolved_native_style(&mut self, cx: &mut Context<Self>) -> Option<NativeStyle> {
        let style = self
            .assets
            .materials
            .provider(MaterialSource::Native)?
            .contributes
            .material
            .native?;
        let effect = match style.effect {
            NativeEffect::Clear => 0,
            NativeEffect::Regular => 1,
            NativeEffect::Blur => 2,
        };
        let Value::Window { effect, radius } = self.resolve_style(
            Value::Window {
                effect,
                radius: style.radius,
            },
            cx,
        ) else {
            return Some(style);
        };
        Some(NativeStyle {
            effect: match effect {
                0 => NativeEffect::Clear,
                1 => NativeEffect::Regular,
                _ => NativeEffect::Blur,
            },
            radius,
        })
    }

    pub(super) fn resolved_surface_style(
        &mut self,
        range: &mut u32,
        cx: &mut Context<Self>,
    ) -> Option<(SurfaceGrade, u8)> {
        let f = self.assets.materials.surface_field()?;
        let grade = if self.dark { f.dark } else { f.light };
        let input = Value::Surface {
            strength: *range as u8,
            dispersion: f.dispersion,
            saturation: grade.saturation,
            brightness: grade.brightness,
            rim: grade.rim_light,
        };
        let Value::Surface {
            strength,
            dispersion,
            saturation,
            brightness,
            rim,
        } = self.resolve_style(input, cx)
        else {
            return None;
        };
        *range = u32::from(strength);
        Some((
            SurfaceGrade {
                saturation,
                brightness,
                rim_light: rim,
            },
            dispersion,
        ))
    }

    pub(crate) fn style_behavior_failed(&self) -> bool {
        self.assets.glass_ui.behavior.failed
    }

    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn behavior_result(&self) -> Option<Value> {
        self.assets.glass_ui.behavior.result
    }
}
