use aether_core::{AppError, Result};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{Shell::*, WindowsAndMessaging::*},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusAction {
    ShowWindow,
    NewWindow,
    Refresh,
    CheckUpdates,
    Quit,
}
const CALLBACK: u32 = WM_APP + 1;
// 与 GPUI 窗口和 aether.rc 共用主程序图标。
const APP_ICON_ID: usize = 1;
pub struct StatusItem {
    window: usize,
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
    pub receiver: Receiver<StatusAction>,
}
impl StatusItem {
    pub fn new() -> Result<Self> {
        let (sender, receiver) = mpsc::channel();
        let (ready, initialized) = mpsc::sync_channel(1);
        let thread = std::thread::Builder::new()
            .name("aether-windows-tray".into())
            .spawn(move || {
                let result = run(sender, &ready);
                if let Err(error) = result {
                    let _ = ready.send(Err(error));
                }
            })
            .map_err(|e| {
                AppError::internal(format!("Cannot start notification area worker: {e}"))
            })?;
        match initialized
            .recv()
            .map_err(|_| AppError::internal("Notification area worker stopped"))?
        {
            Ok((window, thread_id)) => Ok(Self {
                window,
                thread_id,
                thread: Some(thread),
                receiver,
            }),
            Err(error) => {
                let _ = thread.join();
                Err(error)
            }
        }
    }
}
impl Drop for StatusItem {
    fn drop(&mut self) {
        let delivered = post_shutdown(
            || unsafe { PostMessageW(self.window as _, WM_CLOSE, 0, 0) != 0 },
            || unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) != 0 },
        );
        match (self.thread.take(), delivered) {
            (Some(thread), true) => {
                let _ = thread.join();
            }
            (Some(_thread), false) => {
                // Detaching avoids blocking Drop forever, but the worker may
                // outlive this owner in this rare failure case.
            }
            (None, _) => {}
        }
    }
}
fn post_shutdown(close: impl FnOnce() -> bool, quit: impl FnOnce() -> bool) -> bool {
    close() || quit()
}
fn data(window: HWND) -> NOTIFYICONDATAW {
    let mut value = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: CALLBACK,
        ..Default::default()
    };
    for (target, source) in value
        .szTip
        .iter_mut()
        .zip("Aether Explorer GPUI".encode_utf16())
    {
        *target = source;
    }
    value
}
fn run(sender: Sender<StatusAction>, ready: &mpsc::SyncSender<Result<(usize, u32)>>) -> Result<()> {
    let thread_id = unsafe { GetCurrentThreadId() };
    let class = crate::wide::wide(format!("AetherTray-{}", uuid::Uuid::new_v4()));
    let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
    let icon = unsafe { LoadIconW(instance, APP_ICON_ID as *const u16) };
    if icon.is_null() {
        return Err(crate::last_error());
    }
    let definition = WNDCLASSW {
        lpfnWndProc: Some(window_proc),
        hInstance: instance,
        lpszClassName: class.as_ptr(),
        ..Default::default()
    };
    if unsafe { RegisterClassW(&definition) } == 0 {
        return Err(crate::last_error());
    }
    let window = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            class.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        )
    };
    if window.is_null() {
        unsafe {
            UnregisterClassW(class.as_ptr(), instance);
        }
        return Err(crate::last_error());
    }
    let sender = Box::new(sender);
    unsafe {
        SetWindowLongPtrW(
            window,
            GWLP_USERDATA,
            (&*sender as *const Sender<StatusAction>) as isize,
        );
    }
    let mut notification = data(window);
    notification.hIcon = icon;
    notification.uFlags |= NIF_ICON;
    if unsafe { Shell_NotifyIconW(NIM_ADD, &notification) } == 0 {
        unsafe {
            DestroyWindow(window);
            UnregisterClassW(class.as_ptr(), instance);
        }
        return Err(crate::last_error());
    }
    let _ = ready.send(Ok((window as usize, thread_id)));
    let mut message = MSG::default();
    loop {
        let received = unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) };
        if received == -1 {
            let error = crate::last_error();
            unsafe {
                DestroyWindow(window);
                UnregisterClassW(class.as_ptr(), instance);
            }
            return Err(error);
        }
        if received == 0 {
            break;
        }
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    if unsafe { IsWindow(window) } != 0 {
        unsafe { DestroyWindow(window) };
    }
    unsafe {
        UnregisterClassW(class.as_ptr(), instance);
    }
    Ok(())
}
unsafe extern "system" fn window_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if message == CALLBACK {
        let sender = unsafe {
            (GetWindowLongPtrW(window, GWLP_USERDATA) as *const Sender<StatusAction>).as_ref()
        };
        if let Some(sender) = sender {
            if l as u32 == WM_LBUTTONUP {
                let _ = sender.send(StatusAction::ShowWindow);
            }
            if l as u32 == WM_RBUTTONUP {
                let menu = unsafe { CreatePopupMenu() };
                if !menu.is_null() {
                    for (index, title) in [
                        "Show window",
                        "New window",
                        "Refresh",
                        "Check for updates",
                        "Quit",
                    ]
                    .iter()
                    .enumerate()
                    {
                        unsafe {
                            AppendMenuW(
                                menu,
                                MF_STRING,
                                index + 1,
                                crate::wide::wide(title).as_ptr(),
                            );
                        }
                    }
                    let mut point = POINT::default();
                    unsafe {
                        GetCursorPos(&mut point);
                        SetForegroundWindow(window);
                    }
                    let choice = unsafe {
                        TrackPopupMenu(
                            menu,
                            TPM_RETURNCMD | TPM_RIGHTBUTTON,
                            point.x,
                            point.y,
                            0,
                            window,
                            std::ptr::null(),
                        )
                    };
                    let action = match choice {
                        1 => Some(StatusAction::ShowWindow),
                        2 => Some(StatusAction::NewWindow),
                        3 => Some(StatusAction::Refresh),
                        4 => Some(StatusAction::CheckUpdates),
                        5 => Some(StatusAction::Quit),
                        _ => None,
                    };
                    if let Some(action) = action {
                        let _ = sender.send(action);
                    }
                    unsafe {
                        DestroyMenu(menu);
                        PostMessageW(window, WM_NULL, 0, 0);
                    }
                }
            }
        }
        return 0;
    }
    if message == WM_DESTROY {
        let sender = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) };
        unsafe {
            SetWindowLongPtrW(window, GWLP_USERDATA, 0);
            Shell_NotifyIconW(NIM_DELETE, &data(window));
            PostQuitMessage(0);
            if sender != 0 {
                drop(Box::from_raw(sender as *mut Sender<StatusAction>));
            }
        }
        return 0;
    }
    unsafe { DefWindowProcW(window, message, w, l) }
}

#[cfg(test)]
mod tests {
    use super::post_shutdown;
    use std::cell::Cell;

    #[test]
    fn shutdown_uses_window_close_before_thread_quit() {
        let quit_called = Cell::new(false);
        let delivered = post_shutdown(
            || true,
            || {
                quit_called.set(true);
                true
            },
        );

        assert!(delivered);
        assert!(!quit_called.get());
    }

    #[test]
    fn shutdown_falls_back_to_thread_quit_when_window_post_fails() {
        let quit_called = Cell::new(false);
        let delivered = post_shutdown(
            || false,
            || {
                quit_called.set(true);
                true
            },
        );

        assert!(delivered);
        assert!(quit_called.get());
    }

    #[test]
    fn shutdown_does_not_claim_delivery_when_both_posts_fail() {
        assert!(!post_shutdown(|| false, || false));
    }
}
