use aether_core::{AppError, AppErrorKind, Result};
use std::{ffi::c_void, marker::PhantomData, rc::Rc};
use windows_sys::Win32::{
    Foundation::HWND, Graphics::Dwm::*, System::Registry::*, UI::WindowsAndMessaging::*,
};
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
#[derive(Clone, Copy, Debug)]
pub struct SystemAppearance {
    pub dark: bool,
    pub reduce_transparency: bool,
    pub reduce_motion: bool,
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
    let mut animation = ANIMATIONINFO {
        cbSize: std::mem::size_of::<ANIMATIONINFO>() as u32,
        iMinAnimate: 1,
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
        unsafe {
            DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&dark as *const i32).cast(),
                4,
            );
        }
        let requested = material != WindowMaterial::Solid;
        let backdrop: i32 = if requested && !system.reduce_transparency {
            2
        } else {
            1
        };
        let result = unsafe {
            DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE as u32,
                (&backdrop as *const i32).cast(),
                4,
            )
        };
        let supported = result >= 0;
        Ok(AppearanceStatus {
            requested,
            supported,
            applied: requested && supported && !system.reduce_transparency,
            reason: if requested && !supported {
                Some(AppError::new(
                    AppErrorKind::Unsupported,
                    "Windows backdrop requires Windows 11 22H2 or later",
                ))
            } else {
                None
            },
        })
    }
}
