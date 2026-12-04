use aether_core::Result;
use std::{ffi::c_void, path::PathBuf};
use windows_sys::Win32::{Foundation::POINT, UI::WindowsAndMessaging::*};
#[derive(Clone, Debug)]
pub struct MenuEntry {
    pub id: i64,
    pub title: String,
    pub enabled: bool,
    pub icon_path: Option<PathBuf>,
    pub color_swatch: Option<u32>,
    pub children: Vec<MenuEntry>,
}
struct OwnedMenu(HMENU);
impl Drop for OwnedMenu {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.0);
        }
    }
}
fn build(entries: &[MenuEntry], ids: &mut Vec<i64>) -> Result<OwnedMenu> {
    let menu = OwnedMenu(unsafe { CreatePopupMenu() });
    if menu.0.is_null() {
        return Err(crate::last_error());
    }
    for entry in entries {
        let title = crate::wide::wide(entry.title.replace('&', "&&"));
        let disabled = if entry.enabled { MF_ENABLED } else { MF_GRAYED };
        let ok = if entry.title.is_empty() {
            unsafe { AppendMenuW(menu.0, MF_SEPARATOR, 0, std::ptr::null()) }
        } else if entry.children.is_empty() {
            ids.push(entry.id);
            unsafe { AppendMenuW(menu.0, MF_STRING | disabled, ids.len(), title.as_ptr()) }
        } else {
            let child = build(&entry.children, ids)?;
            let result = unsafe {
                AppendMenuW(
                    menu.0,
                    MF_POPUP | disabled,
                    child.0 as usize,
                    title.as_ptr(),
                )
            };
            if result != 0 {
                std::mem::forget(child);
            }
            result
        };
        if ok == 0 {
            return Err(crate::last_error());
        }
    }
    Ok(menu)
}
/// # Safety
/// `view` 是调用方窗口的有效 HWND。菜单关闭前窗口必须存活。
pub unsafe fn popup_for_view(
    view: *mut c_void,
    entries: &[MenuEntry],
) -> impl std::future::Future<Output = Result<Option<i64>>> + use<> {
    let hwnd = view as usize;
    let entries = entries.to_vec();
    super::shell::background(move || {
        let mut ids = Vec::new();
        let menu = build(&entries, &mut ids)?;
        let mut point = POINT::default();
        if unsafe { GetCursorPos(&mut point) } == 0 {
            return Err(crate::last_error());
        }
        unsafe {
            SetForegroundWindow(hwnd as _);
        }
        let selected = unsafe {
            TrackPopupMenu(
                menu.0,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                point.x,
                point.y,
                0,
                hwnd as _,
                std::ptr::null(),
            )
        };
        unsafe {
            PostMessageW(hwnd as _, WM_NULL, 0, 0);
        }
        Ok(selected
            .checked_sub(1)
            .and_then(|index| ids.get(index as usize))
            .copied())
    })
}
