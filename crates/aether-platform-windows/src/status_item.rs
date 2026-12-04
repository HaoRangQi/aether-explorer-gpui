use aether_core::{AppError, Result};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::JoinHandle,
};
use windows_sys::Win32::{
    Foundation::*,
    System::LibraryLoader::GetModuleHandleW,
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
pub struct StatusItem {
    window: usize,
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
            Ok(window) => Ok(Self {
                window,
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
        unsafe {
            PostMessageW(self.window as _, WM_CLOSE, 0, 0);
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
fn data(window: HWND) -> NOTIFYICONDATAW {
    let mut value = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: CALLBACK,
        hIcon: unsafe { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION) },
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
fn run(sender: Sender<StatusAction>, ready: &mpsc::SyncSender<Result<usize>>) -> Result<()> {
    let class = crate::wide::wide(format!("AetherTray-{}", uuid::Uuid::new_v4()));
    let instance = unsafe { GetModuleHandleW(std::ptr::null()) };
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
    if unsafe { Shell_NotifyIconW(NIM_ADD, &data(window)) } == 0 {
        unsafe {
            DestroyWindow(window);
            UnregisterClassW(class.as_ptr(), instance);
        }
        return Err(crate::last_error());
    }
    let _ = ready.send(Ok(window as usize));
    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    unsafe {
        UnregisterClassW(class.as_ptr(), instance);
    }
    Ok(())
}
unsafe extern "system" fn window_proc(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let sender = unsafe {
        (GetWindowLongPtrW(window, GWLP_USERDATA) as *const Sender<StatusAction>).as_ref()
    };
    if message == CALLBACK {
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
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &data(window));
            PostQuitMessage(0);
        }
        return 0;
    }
    unsafe { DefWindowProcW(window, message, w, l) }
}
