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

#[cfg(feature = "test-support")]
pub mod testing;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowMaterial {
    #[default]
    Solid,
    Blur,
    LiquidGlass,
    Glass {
        clear: bool,
        radius: u8,
    },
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
#[derive(Clone, Copy, Debug)]
pub struct SystemAppearance {
    pub dark: bool,
    pub reduce_transparency: bool,
    pub increase_contrast: bool,
    pub reduce_motion: bool,
}

pub fn system_appearance() -> Result<SystemAppearance> {
    let marker = super::main_thread()?;
    let app = NSApplication::sharedApplication(marker);
    let names = NSArray::from_retained_slice(&[
        NSString::from_str("NSAppearanceNameAqua"),
        NSString::from_str("NSAppearanceNameDarkAqua"),
    ]);
    let appearance: Retained<AnyObject> = unsafe { msg_send![&*app, effectiveAppearance] };
    let name: Option<Retained<NSString>> =
        unsafe { msg_send![&*appearance, bestMatchFromAppearancesWithNames:&*names] };
    let workspace = NSWorkspace::sharedWorkspace();
    let appearance = SystemAppearance {
        dark: name.is_some_and(|n| n.to_string() == "NSAppearanceNameDarkAqua"),
        reduce_transparency: unsafe {
            msg_send![&*workspace, accessibilityDisplayShouldReduceTransparency]
        },
        increase_contrast: unsafe {
            msg_send![&*workspace, accessibilityDisplayShouldIncreaseContrast]
        },
        reduce_motion: unsafe { msg_send![&*workspace, accessibilityDisplayShouldReduceMotion] },
    };
    #[cfg(feature = "test-support")]
    let appearance = testing::apply(appearance);
    Ok(appearance)
}

/// Holds a sibling behind the GPUI content view, leaving its native view tree,
/// event handling, and first responder unchanged. GPUI must render transparent
/// pixels where the native surface should show through.
pub struct WindowEffects {
    window: Retained<AnyObject>,
    content: Retained<AnyObject>,
    effect: Option<Retained<AnyObject>>,
    original_opaque: bool,
    original_background: Retained<AnyObject>,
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
        Ok(Self {
            window,
            content,
            effect: None,
            original_opaque,
            original_background,
            _main_thread: PhantomData,
        })
    }

    pub fn apply(
        &mut self,
        material: WindowMaterial,
        appearance: WindowAppearance,
    ) -> Result<AppearanceStatus> {
        super::main_thread()?;
        self.set_appearance(appearance)?;
        self.remove_effect();
        let requested = material != WindowMaterial::Solid;
        if !requested {
            return Ok(AppearanceStatus {
                requested,
                supported: true,
                applied: false,
                reason: None,
            });
        }
        let class_name = match material {
            WindowMaterial::LiquidGlass | WindowMaterial::Glass { .. } => c"NSGlassEffectView",
            WindowMaterial::Blur => c"NSVisualEffectView",
            WindowMaterial::Solid => unreachable!(),
        };
        let Some(class) = AnyClass::get(class_name) else {
            return Ok(AppearanceStatus {
                requested,
                supported: false,
                applied: false,
                reason: Some(
                    AppError::new(
                        AppErrorKind::Unsupported,
                        "Liquid Glass requires macOS 26 or later",
                    )
                    .with_code("appearance.os_version"),
                ),
            });
        };
        if system_appearance()?.reduce_transparency {
            return Ok(AppearanceStatus {
                requested,
                supported: true,
                applied: false,
                reason: Some(
                    AppError::new(
                        AppErrorKind::Unsupported,
                        "Reduce Transparency is enabled in macOS Accessibility settings",
                    )
                    .with_code("appearance.reduce_transparency"),
                ),
            });
        }
        let parent: Option<Retained<AnyObject>> = unsafe { msg_send![&*self.content, superview] };
        let Some(parent) = parent else {
            return Ok(AppearanceStatus {
                requested,
                supported: true,
                applied: false,
                reason: Some(
                    AppError::new(
                        AppErrorKind::Busy,
                        "The window content view is not attached yet",
                    )
                    .with_code("appearance.not_attached"),
                ),
            });
        };
        let frame: NSRect = unsafe { msg_send![&*self.content, frame] };
        let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
        let effect: Retained<AnyObject> = unsafe { msg_send![allocated, initWithFrame:frame] };
        unsafe {
            let _: () = msg_send![&*effect, setAutoresizingMask:18usize]; // width | height
            match material {
                WindowMaterial::LiquidGlass | WindowMaterial::Glass { .. } => {
                    let (clear, radius) = match material {
                        WindowMaterial::Glass { clear, radius } => (clear, radius),
                        _ => (true, 18), // 兼容旧版平台调用者。
                    };
                    let _: () = msg_send![&*effect, setStyle:clear as isize];
                    let _: () = msg_send![&*effect, setCornerRadius:f64::from(radius)];
                }
                WindowMaterial::Blur => {
                    let _: () = msg_send![&*effect, setMaterial:13isize]; // HUD window
                    let _: () = msg_send![&*effect, setBlendingMode:0isize]; // behind window
                    let _: () = msg_send![&*effect, setState:0isize]; // follows active state
                }
                WindowMaterial::Solid => unreachable!(),
            }
            let _: () = msg_send![&*parent, addSubview:&*effect, positioned:-1isize, relativeTo:&*self.content];
            let clear: Retained<AnyObject> = msg_send![
                AnyClass::get(c"NSColor").expect("AppKit NSColor"),
                clearColor
            ];
            let _: () = msg_send![&*self.window, setOpaque:false];
            let _: () = msg_send![&*self.window, setBackgroundColor:&*clear];
        }
        let attached: Option<Retained<AnyObject>> = unsafe { msg_send![&*effect, superview] };
        let applied = attached.is_some();
        self.effect = Some(effect);
        Ok(AppearanceStatus {
            requested,
            supported: true,
            applied,
            reason: (!applied).then(|| {
                AppError::internal("Native window material could not attach")
                    .with_code("appearance.attach_failed")
            }),
        })
    }

    fn set_appearance(&self, preference: WindowAppearance) -> Result<()> {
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
                let _: () = msg_send![&*self.window, setOpaque:self.original_opaque];
                let _: () = msg_send![&*self.window, setBackgroundColor:&*self.original_background];
            }
        }
    }
}
impl Drop for WindowEffects {
    fn drop(&mut self) {
        self.remove_effect();
    }
}
