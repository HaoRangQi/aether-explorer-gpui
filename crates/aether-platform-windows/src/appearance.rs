pub use crate::appearance_policy::WindowMaterial;
use crate::appearance_policy::{Backdrop, backdrop_policy};
use aether_core::{AppError, AppErrorKind, Result};
use std::{ffi::c_void, marker::PhantomData, rc::Rc};
use windows_sys::Win32::{
    Foundation::HWND,
    Graphics::Dwm::*,
    System::Registry::*,
    UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
    UI::WindowsAndMessaging::*,
};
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
fn appearance_status(
    policy: crate::appearance_policy::BackdropPolicy,
    backdrop_result: i32,
    appearance_result: i32,
) -> AppearanceStatus {
    let supported = policy.supported && backdrop_result >= 0;
    let backdrop_reason = if !policy.supported {
        policy
            .reason
            .map(|reason| AppError::new(AppErrorKind::Unsupported, reason))
    } else if policy.requested && backdrop_result < 0 {
        Some(
            AppError::new(
                AppErrorKind::Unsupported,
                format!(
                    "Windows backdrop attribute failed with HRESULT 0x{:08X}",
                    backdrop_result as u32
                ),
            )
            .with_code(format!(
                "appearance.backdrop.{:08x}",
                backdrop_result as u32
            )),
        )
    } else {
        policy
            .reason
            .map(|reason| AppError::new(AppErrorKind::Unsupported, reason))
    };
    let appearance_reason = (appearance_result < 0).then(|| {
        AppError::new(
            AppErrorKind::Unsupported,
            format!(
                "Windows dark-mode attribute failed with HRESULT 0x{:08X}",
                appearance_result as u32
            ),
        )
        .with_code(format!(
            "appearance.dark_mode.{:08x}",
            appearance_result as u32
        ))
    });
    let reason = match (backdrop_reason, appearance_reason) {
        (Some(mut reason), Some(appearance_reason)) => {
            reason.detail.push_str("; ");
            reason.detail.push_str(&appearance_reason.detail);
            Some(reason)
        }
        (reason, appearance_reason) => reason.or(appearance_reason),
    };
    AppearanceStatus {
        requested: policy.requested,
        supported,
        applied: policy.applied && supported,
        reason,
    }
}
fn preference(name: &str, default: u32) -> u32 {
    let mut value = default;
    let mut size = 4;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            crate::wide::wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
                .as_ptr(),
            crate::wide::wide(name).as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut size,
        );
    }
    value
}
pub fn system_appearance() -> Result<SystemAppearance> {
    let mut contrast = HIGHCONTRASTW {
        cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
        dwFlags: 0,
        lpszDefaultScheme: std::ptr::null_mut(),
    };
    let mut animation = ANIMATIONINFO {
        cbSize: std::mem::size_of::<ANIMATIONINFO>() as u32,
        iMinAnimate: 1,
    };
    let contrast_read = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            (&mut contrast as *mut HIGHCONTRASTW).cast(),
            0,
        ) != 0
    };
    unsafe {
        SystemParametersInfoW(
            SPI_GETANIMATION,
            animation.cbSize,
            (&mut animation as *mut ANIMATIONINFO).cast(),
            0,
        );
    }
    Ok(SystemAppearance {
        dark: preference("AppsUseLightTheme", 1) == 0,
        reduce_transparency: preference("EnableTransparency", 1) == 0,
        // 读取失败时保守地禁用透明效果。
        increase_contrast: !contrast_read || contrast.dwFlags & HCF_HIGHCONTRASTON != 0,
        reduce_motion: animation.iMinAnimate == 0,
    })
}
pub struct WindowEffects {
    hwnd: HWND,
    _thread: PhantomData<Rc<()>>,
}
impl WindowEffects {
    /// # Safety
    /// `view` 必须是当前线程仍存活的 GPUI HWND，owner 不能跨线程。
    pub unsafe fn from_view(view: *mut c_void) -> Result<Self> {
        if unsafe { IsWindow(view) } == 0 {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "A live window is required",
            ));
        }
        Ok(Self {
            hwnd: view,
            _thread: PhantomData,
        })
    }
    pub fn apply(
        &mut self,
        material: WindowMaterial,
        appearance: WindowAppearance,
    ) -> Result<AppearanceStatus> {
        let system = system_appearance()?;
        let dark: i32 = match appearance {
            WindowAppearance::System => system.dark,
            WindowAppearance::Dark => true,
            WindowAppearance::Light => false,
        } as i32;
        let appearance_result = unsafe {
            DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&dark as *const i32).cast(),
                4,
            )
        };
        let policy = backdrop_policy(material, system.reduce_transparency);
        let backdrop = match policy.backdrop {
            Backdrop::None => DWMSBT_NONE,
            Backdrop::Transient => DWMSBT_TRANSIENTWINDOW,
        };
        let result = unsafe {
            DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE as u32,
                (&backdrop as *const i32).cast(),
                4,
            )
        };
        Ok(appearance_status(policy, result, appearance_result))
    }
}

#[cfg(test)]
mod tests {
    use super::appearance_status;
    use crate::appearance_policy::{WindowMaterial, backdrop_policy};

    #[test]
    fn dark_mode_hresult_is_reported_without_changing_backdrop_result() {
        let status = appearance_status(
            backdrop_policy(WindowMaterial::Blur, false),
            0,
            0x8007_0057u32 as i32,
        );

        assert!(status.supported && status.applied);
        assert_eq!(
            status.reason.as_ref().map(|error| error.code.as_str()),
            Some("appearance.dark_mode.80070057")
        );
    }

    #[test]
    fn backdrop_hresult_is_preserved_and_not_reported_as_an_os_version() {
        let status = appearance_status(
            backdrop_policy(WindowMaterial::Blur, false),
            0x8007_0057u32 as i32,
            0,
        );

        assert!(!status.supported && !status.applied);
        assert_eq!(
            status.reason.as_ref().map(|error| error.code.as_str()),
            Some("appearance.backdrop.80070057")
        );
    }
}
