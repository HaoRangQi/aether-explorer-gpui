//! Optional native window surfaces. Owners never leave the AppKit thread.
use aether_core::{AppError, AppErrorKind, Result};
use objc2::{
    msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
};
use objc2_app_kit::{NSApplication, NSWorkspace};
use objc2_foundation::{NSArray, NSRect, NSString};
use std::{ffi::c_void, marker::PhantomData, rc::Rc};

mod accessibility;
#[cfg(feature = "test-support")]
pub mod testing;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowMaterial {
    #[default]
    Solid,
    Blur,
    LiquidGlass,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowAppearance {
    #[default]
    System,
    Light,
    Dark,
}
#[derive(Clone, Debug)]
pub struct AppearanceStatus {
    pub requested: bool,
    pub supported: bool,
    pub applied: bool,
    pub reason: Option<AppError>,
}
impl AppearanceStatus {
    fn inactive(material: WindowMaterial, supported: bool, reason: Option<AppError>) -> Self {
        Self {
            requested: material != WindowMaterial::Solid,
            supported,
            applied: false,
            reason,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SystemAppearance {
    pub dark: bool,
    pub reduce_transparency: bool,
    pub increase_contrast: bool,
    pub reduce_motion: bool,
}

pub fn system_appearance() -> Result<SystemAppearance> {
    let marker = super::main_thread()?;
    #[cfg(feature = "test-support")]
    if let Some(appearance) = testing::system_override() {
        return Ok(appearance);
    }
    let app = NSApplication::sharedApplication(marker);
    let names = NSArray::from_retained_slice(&[
        NSString::from_str("NSAppearanceNameAqua"),
        NSString::from_str("NSAppearanceNameDarkAqua"),
    ]);
    let appearance: Retained<AnyObject> = unsafe { msg_send![&*app, effectiveAppearance] };
    let name: Option<Retained<NSString>> =
        unsafe { msg_send![&*appearance, bestMatchFromAppearancesWithNames:&*names] };
    let workspace = NSWorkspace::sharedWorkspace();
    Ok(SystemAppearance {
        dark: name.is_some_and(|n| n.to_string() == "NSAppearanceNameDarkAqua"),
        reduce_transparency: unsafe {
            msg_send![&*workspace, accessibilityDisplayShouldReduceTransparency]
        },
        increase_contrast: unsafe {
            msg_send![&*workspace, accessibilityDisplayShouldIncreaseContrast]
        },
        reduce_motion: unsafe { msg_send![&*workspace, accessibilityDisplayShouldReduceMotion] },
    })
}

/// Holds a sibling behind the GPUI content view, leaving its native view tree,
/// event handling, and first responder unchanged. GPUI must render transparent
/// pixels where the native surface should show through.
pub struct WindowEffects {
    window: Retained<AnyObject>,
    content: Retained<AnyObject>,
    effect: Option<Retained<AnyObject>>,
    material: WindowMaterial,
    original_opaque: bool,
    original_background: Retained<AnyObject>,
    accessibility: accessibility::AccessibilityObserver,
    system: SystemAppearance,
    system_revision: u64,
    #[cfg(feature = "test-support")]
    failure: std::cell::Cell<Option<testing::FailurePoint>>,
    _main_thread: PhantomData<Rc<()>>,
}
impl WindowEffects {
    /// # Safety
    /// `ns_view` must point to a live NSView belonging to the current window.
    /// Create and retain this owner on the main thread while that window is open.
    pub unsafe fn from_view(ns_view: *mut c_void) -> Result<Self> {
        super::main_thread()?;
        let view = unsafe { ns_view.cast::<AnyObject>().as_ref() }.ok_or_else(|| {
            AppError::new(
                AppErrorKind::InvalidPath,
                "A live native window view is required",
            )
        })?;
        let window: Option<Retained<AnyObject>> = unsafe { msg_send![view, window] };
        let window = window.ok_or_else(|| {
            AppError::new(
                AppErrorKind::Busy,
                "Native view is not attached to a window",
            )
        })?;
        let content: Retained<AnyObject> = unsafe { msg_send![&*window, contentView] };
        let original_opaque = unsafe { msg_send![&*window, isOpaque] };
        let original_background = unsafe { msg_send![&*window, backgroundColor] };
        let system = system_appearance()?;
        let accessibility = accessibility::AccessibilityObserver::new()?;
        Ok(Self {
            window,
            content,
            effect: None,
            material: WindowMaterial::Solid,
            original_opaque,
            original_background,
            accessibility,
            system,
            system_revision: 0,
            #[cfg(feature = "test-support")]
            failure: std::cell::Cell::new(None),
            _main_thread: PhantomData,
        })
    }

    pub fn apply(
        &mut self,
        material: WindowMaterial,
        appearance: WindowAppearance,
    ) -> Result<AppearanceStatus> {
        super::main_thread()?;
        let result = self.apply_inner(material, appearance);
        if !result.as_ref().is_ok_and(|status| status.applied) {
            self.remove_effect();
            self.restore_window();
        }
        result
    }

    pub fn system_revision(&self) -> u64 {
        self.accessibility.revision()
    }

    pub fn supports_material(&self, material: WindowMaterial) -> bool {
        match material {
            WindowMaterial::Solid => true,
            WindowMaterial::Blur => AnyClass::get(c"NSVisualEffectView").is_some(),
            WindowMaterial::LiquidGlass => AnyClass::get(c"NSGlassEffectView").is_some(),
        }
    }

    pub fn subscribe_accessibility(&self) -> tokio::sync::watch::Receiver<u64> {
        self.accessibility.subscribe()
    }

    pub fn current_system_appearance(&mut self) -> Result<SystemAppearance> {
        super::main_thread()?;
        let revision = self.system_revision();
        if self.system_revision != revision {
            self.system = system_appearance()?;
            self.system_revision = revision;
        }
        Ok(self.system)
    }

    fn apply_inner(
        &mut self,
        material: WindowMaterial,
        appearance: WindowAppearance,
    ) -> Result<AppearanceStatus> {
        self.set_appearance(appearance)?;
        if material == WindowMaterial::Solid {
            return Ok(AppearanceStatus::inactive(material, true, None));
        }
        let class_name = match material {
            WindowMaterial::LiquidGlass => c"NSGlassEffectView",
            WindowMaterial::Blur => c"NSVisualEffectView",
            WindowMaterial::Solid => unreachable!(),
        };
        let Some(class) = AnyClass::get(class_name) else {
            return Ok(AppearanceStatus::inactive(
                material,
                false,
                Some(
                    AppError::new(
                        AppErrorKind::Unsupported,
                        "Liquid Glass requires macOS 26 or later",
                    )
                    .with_code("appearance.os_version"),
                ),
            ));
        };
        if let Some(reason) = material_policy(material, self.current_system_appearance()?) {
            return Ok(AppearanceStatus::inactive(material, true, Some(reason)));
        }
        let parent: Option<Retained<AnyObject>> = unsafe { msg_send![&*self.content, superview] };
        let Some(parent) = parent else {
            return Ok(AppearanceStatus::inactive(
                material,
                true,
                Some(
                    AppError::new(
                        AppErrorKind::Busy,
                        "The window content view is not attached yet",
                    )
                    .with_code("appearance.not_attached"),
                ),
            ));
        };
        let frame: NSRect = unsafe { msg_send![&*self.content, frame] };
        if frame.size.width <= 0. || frame.size.height <= 0. {
            return Err(
                AppError::internal("Native window material has empty bounds")
                    .with_code("appearance.not_attached"),
            );
        }
        let applied = self.attach_effect(material, class, &parent, frame)?;
        if applied {
            unsafe {
                let clear: Retained<AnyObject> = msg_send![
                    AnyClass::get(c"NSColor").expect("AppKit NSColor"),
                    clearColor
                ];
                let _: () = msg_send![&*self.window, setOpaque:false];
                let _: () = msg_send![&*self.window, setBackgroundColor:&*clear];
            }
        }
        Ok(AppearanceStatus {
            requested: true,
            supported: true,
            applied,
            reason: (!applied).then(|| {
                AppError::internal("Native window material could not attach")
                    .with_code("appearance.attach_failed")
            }),
        })
    }

    fn attach_effect(
        &mut self,
        material: WindowMaterial,
        class: &AnyClass,
        parent: &AnyObject,
        frame: NSRect,
    ) -> Result<bool> {
        if self.material != material {
            self.remove_effect();
        }
        if self.effect.is_none() {
            let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
            let effect: Option<Retained<AnyObject>> =
                unsafe { msg_send![allocated, initWithFrame:frame] };
            self.effect = Some(effect.ok_or_else(|| {
                AppError::internal("Native window material could not initialize")
                    .with_code("appearance.attach_failed")
            })?);
            self.material = material;
        }
        let effect = self.effect.as_ref().unwrap();
        unsafe {
            let _: () = msg_send![&**effect, setFrame:frame];
            let _: () = msg_send![&**effect, setAutoresizingMask:18usize]; // width | height
            match material {
                WindowMaterial::LiquidGlass => {
                    let _: () = msg_send![&**effect, setStyle:0isize];
                    let _: () = msg_send![&**effect, setCornerRadius:18.0f64];
                }
                WindowMaterial::Blur => {
                    let _: () = msg_send![&**effect, setMaterial:13isize]; // HUD window
                    let _: () = msg_send![&**effect, setBlendingMode:0isize]; // behind window
                    let _: () = msg_send![&**effect, setState:0isize]; // follows active state
                }
                WindowMaterial::Solid => unreachable!(),
            }
            #[cfg(feature = "test-support")]
            let attach = !self.fail_at(testing::FailurePoint::Attach);
            #[cfg(not(feature = "test-support"))]
            let attach = true;
            if attach {
                let attached: Option<Retained<AnyObject>> = msg_send![&**effect, superview];
                if !attached
                    .as_deref()
                    .is_some_and(|attached| std::ptr::eq(attached, parent))
                {
                    let _: () = msg_send![parent, addSubview:&**effect, positioned:-1isize, relativeTo:&*self.content];
                }
            } else {
                let _: () = msg_send![&**effect, removeFromSuperview];
            }
        }
        let attached: Option<Retained<AnyObject>> = unsafe { msg_send![&**effect, superview] };
        let content: Retained<AnyObject> = unsafe { msg_send![&*self.window, contentView] };
        Ok(attached
            .as_deref()
            .is_some_and(|attached| std::ptr::eq(attached, parent))
            && std::ptr::eq(&*content, &*self.content))
    }

    fn set_appearance(&self, preference: WindowAppearance) -> Result<()> {
        #[cfg(feature = "test-support")]
        if self.fail_at(testing::FailurePoint::Appearance) {
            return Err(AppError::internal("Injected native appearance failure"));
        }
        let name = match preference {
            WindowAppearance::System => None,
            WindowAppearance::Light => Some("NSAppearanceNameAqua"),
            WindowAppearance::Dark => Some("NSAppearanceNameDarkAqua"),
        };
        let appearance: Option<Retained<AnyObject>> = if let Some(name) = name {
            let class = AnyClass::get(c"NSAppearance").ok_or_else(|| {
                AppError::new(AppErrorKind::Unsupported, "AppKit appearance unavailable")
            })?;
            unsafe { msg_send![class, appearanceNamed:&*NSString::from_str(name)] }
        } else {
            None
        };
        unsafe {
            let _: () = msg_send![&*self.window, setAppearance:appearance.as_deref()];
        }
        Ok(())
    }

    fn remove_effect(&mut self) {
        if let Some(effect) = self.effect.take() {
            unsafe {
                let _: () = msg_send![&*effect, removeFromSuperview];
            }
        }
        self.material = WindowMaterial::Solid;
    }

    /// GPUI 必须先同步 renderer 为 Opaque，再调用恢复；恢复之后不可再用 setter 覆盖背景。
    pub fn restore_window(&self) {
        unsafe {
            let _: () = msg_send![&*self.window, setOpaque:self.original_opaque];
            let _: () = msg_send![&*self.window, setBackgroundColor:&*self.original_background];
        }
    }
}
impl Drop for WindowEffects {
    fn drop(&mut self) {
        self.accessibility.stop();
        self.remove_effect();
        self.restore_window();
    }
}

fn material_policy(material: WindowMaterial, system: SystemAppearance) -> Option<AppError> {
    if material == WindowMaterial::Solid {
        None
    } else if system.reduce_transparency {
        Some(
            AppError::new(
                AppErrorKind::Unsupported,
                "Reduce Transparency is enabled in macOS Accessibility settings",
            )
            .with_code("appearance.reduce_transparency"),
        )
    } else if system.increase_contrast {
        Some(
            AppError::new(
                AppErrorKind::Unsupported,
                "Increase Contrast is enabled in macOS Accessibility settings",
            )
            .with_code("appearance.increase_contrast"),
        )
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_policy_preserves_solid_and_blocks_only_accessibility_materials() {
        for material in [
            WindowMaterial::Solid,
            WindowMaterial::Blur,
            WindowMaterial::LiquidGlass,
        ] {
            for reduce_transparency in [false, true] {
                for increase_contrast in [false, true] {
                    for reduce_motion in [false, true] {
                        let system = SystemAppearance {
                            reduce_transparency,
                            increase_contrast,
                            reduce_motion,
                            dark: true,
                        };
                        let reason = material_policy(material, system);
                        assert_eq!(
                            reason.is_some(),
                            material != WindowMaterial::Solid
                                && (reduce_transparency || increase_contrast)
                        );
                        if let Some(reason) = reason {
                            assert_eq!(
                                reason.code,
                                if reduce_transparency {
                                    "appearance.reduce_transparency"
                                } else {
                                    "appearance.increase_contrast"
                                }
                            );
                        }
                    }
                }
            }
        }
    }
}
