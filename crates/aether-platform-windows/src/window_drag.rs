use aether_core::{AppError, AppErrorKind, Result};
use std::{cell::Cell, ffi::c_void, time::Duration};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{HiDpi::GetDpiForWindow, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenPoint {
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    Moved,
    Released,
    Cancelled,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragSample {
    pub position: ScreenPoint,
    pub phase: DragPhase,
}
pub struct WindowGeometry {
    pub frame: ScreenRect,
    pub content: ScreenRect,
    pub window_number: isize,
    pub fullscreen: bool,
}
pub fn double_click_interval() -> Duration {
    Duration::from_millis(unsafe { GetDoubleClickTime() } as u64)
}
pub struct DragTracker {
    finished: Cell<bool>,
}
impl DragTracker {
    pub fn new() -> Result<Self> {
        Ok(Self {
            finished: Cell::new(false),
        })
    }
    pub fn drain(&self) -> Vec<DragSample> {
        if self.finished.get() {
            return Vec::new();
        }
        let Ok(position) = current_pointer() else {
            self.finished.set(true);
            return vec![DragSample {
                position: ScreenPoint::default(),
                phase: DragPhase::Cancelled,
            }];
        };
        let phase = if unsafe { GetAsyncKeyState(VK_ESCAPE as i32) } < 0 {
            DragPhase::Cancelled
        } else if unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } >= 0 {
            DragPhase::Released
        } else {
            DragPhase::Moved
        };
        self.finished.set(phase != DragPhase::Moved);
        vec![DragSample { position, phase }]
    }
}
pub fn current_pointer() -> Result<ScreenPoint> {
    let mut point = POINT::default();
    if unsafe { GetCursorPos(&mut point) } == 0 {
        return Err(crate::last_error());
    }
    let scale = scale(unsafe { WindowFromPoint(point) });
    Ok(ScreenPoint {
        x: point.x as f32 / scale,
        y: point.y as f32 / scale,
    })
}
fn scale(hwnd: HWND) -> f32 {
    (unsafe { GetDpiForWindow(hwnd) }.max(96) as f32) / 96.0
}
fn rect(value: RECT, scale: f32) -> ScreenRect {
    ScreenRect {
        x: value.left as f32 / scale,
        y: value.top as f32 / scale,
        width: (value.right - value.left) as f32 / scale,
        height: (value.bottom - value.top) as f32 / scale,
    }
}
/// # Safety
/// view 必须是调用线程存活窗口的 HWND。
pub unsafe fn view_geometry(view: *mut c_void) -> Result<WindowGeometry> {
    let mut frame = RECT::default();
    let mut content = RECT::default();
    let mut origin = POINT::default();
    if unsafe { GetWindowRect(view, &mut frame) } == 0
        || unsafe { GetClientRect(view, &mut content) } == 0
        || unsafe { ClientToScreen(view, &mut origin) } == 0
    {
        return Err(crate::last_error());
    }
    content.right += origin.x;
    content.bottom += origin.y;
    content.left = origin.x;
    content.top = origin.y;
    let mut monitor = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        GetMonitorInfoW(
            MonitorFromWindow(view, MONITOR_DEFAULTTONEAREST),
            &mut monitor,
        );
    }
    let fullscreen = frame.left == monitor.rcMonitor.left
        && frame.top == monitor.rcMonitor.top
        && frame.right == monitor.rcMonitor.right
        && frame.bottom == monitor.rcMonitor.bottom;
    Ok(WindowGeometry {
        frame: rect(frame, scale(view)),
        content: rect(content, scale(view)),
        window_number: view as isize,
        fullscreen,
    })
}
/// # Safety
/// view 必须属于当前线程并在调用期间有效。
pub unsafe fn toggle_maximize(view: *mut c_void) -> Result<()> {
    if unsafe { IsWindow(view) } == 0 {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "A live window is required",
        ));
    }
    let command = if unsafe { IsZoomed(view) } != 0 {
        SW_RESTORE
    } else {
        SW_MAXIMIZE
    };
    // ShowWindow 返回旧可见态，0 不代表调用失败。
    unsafe { ShowWindow(view, command) };
    Ok(())
}
/// # Safety
/// view 必须属于当前线程并在调用期间有效。
pub unsafe fn set_frame(view: *mut c_void, frame: ScreenRect) -> Result<()> {
    let scale = scale(view);
    if unsafe {
        SetWindowPos(
            view,
            std::ptr::null_mut(),
            (frame.x * scale).round() as i32,
            (frame.y * scale).round() as i32,
            (frame.width * scale).round() as i32,
            (frame.height * scale).round() as i32,
            SWP_NOACTIVATE | SWP_NOZORDER,
        )
    } == 0
    {
        return Err(crate::last_error());
    }
    Ok(())
}
/// # Safety
/// view 必须属于当前线程并在调用期间有效。
pub unsafe fn set_mouse_passthrough(view: *mut c_void, passthrough: bool) -> Result<()> {
    let style = unsafe { GetWindowLongPtrW(view, GWL_EXSTYLE) };
    unsafe {
        SetWindowLongPtrW(
            view,
            GWL_EXSTYLE,
            if passthrough {
                style | WS_EX_TRANSPARENT as isize
            } else {
                style & !(WS_EX_TRANSPARENT as isize)
            },
        );
    }
    Ok(())
}
pub fn window_at_point(point: ScreenPoint, excluding: &[isize]) -> Result<Option<isize>> {
    let mut hwnd = unsafe { GetTopWindow(std::ptr::null_mut()) };
    while !hwnd.is_null() {
        if !excluding.contains(&(hwnd as isize)) && unsafe { IsWindowVisible(hwnd) } != 0 {
            let mut bounds = RECT::default();
            unsafe {
                GetWindowRect(hwnd, &mut bounds);
            }
            let bounds = rect(bounds, scale(hwnd));
            if point.x >= bounds.x
                && point.y >= bounds.y
                && point.x < bounds.x + bounds.width
                && point.y < bounds.y + bounds.height
            {
                return Ok(Some(hwnd as isize));
            }
        }
        hwnd = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
    }
    Ok(None)
}
pub fn clamp_frame_to_visible_screen(
    frame: ScreenRect,
    pointer: ScreenPoint,
) -> Result<ScreenRect> {
    let scale = scale(unsafe { GetForegroundWindow() });
    let monitor = unsafe {
        MonitorFromPoint(
            POINT {
                x: (pointer.x * scale) as i32,
                y: (pointer.y * scale) as i32,
            },
            MONITOR_DEFAULTTOPRIMARY,
        )
    };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return Err(AppError::new(
            AppErrorKind::Busy,
            "Cannot read display work area",
        ));
    }
    Ok(clamp_frame(frame, rect(info.rcWork, scale)))
}
pub fn clamp_frame(frame: ScreenRect, work: ScreenRect) -> ScreenRect {
    ScreenRect {
        x: frame
            .x
            .clamp(work.x, work.x + (work.width - frame.width).max(0.0)),
        y: frame
            .y
            .clamp(work.y, work.y + (work.height - frame.height).max(0.0)),
        ..frame
    }
}
