//! App-local input for the isolated native scenario; never posts system-wide input.
use super::*;
use objc2::msg_send;
use objc2_app_kit::{NSApplication, NSEventModifierFlags};
use objc2_foundation::{NSNotFound, NSRange, NSString};

pub enum PointerPhase {
    Down,
    Drag,
    Up,
}

/// Queues a mouse event addressed to the test application's own window.
///
/// # Safety
/// `ns_view` must belong to a live test window on the application's main thread.
pub unsafe fn post_pointer(
    ns_view: *mut c_void,
    point: ScreenPoint,
    phase: PointerPhase,
) -> Result<()> {
    let marker = super::super::main_thread()?;
    let window = view_window(unsafe { native_view(ns_view) }?)?;
    let location = window.convertPointFromScreen(to_native_point(point, primary_top(marker)?));
    let kind = match phase {
        PointerPhase::Down => NSEventType::LeftMouseDown,
        PointerPhase::Drag => NSEventType::LeftMouseDragged,
        PointerPhase::Up => NSEventType::LeftMouseUp,
    };
    #[allow(deprecated)]
    let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        kind,
        location,
        NSEventModifierFlags::empty(),
        0.,
        window.windowNumber(),
        None,
        0,
        1,
        if matches!(kind, NSEventType::LeftMouseUp) { 0. } else { 1. },
    ).ok_or_else(|| AppError::new(AppErrorKind::Internal, "Could not create app-local test mouse event"))?;
    NSApplication::sharedApplication(marker).postEvent_atStart(&event, false);
    Ok(())
}

/// 在本窗口的 NSTextInputClient 上开始预编辑，不改系统输入法。
///
/// # Safety
/// 传入主线程中仍存活的 GPUI 文本客户视图。消息会回调 GPUI，不能持有窗口借用。
pub unsafe fn mark_text(ns_view: *mut c_void, text: &str) -> Result<()> {
    super::super::main_thread()?;
    let view = unsafe { native_view(ns_view) }?;
    let text = NSString::from_str(text);
    unsafe {
        let _: () = msg_send![view, setMarkedText: &*text,
            selectedRange: NSRange::new(text.length(), 0),
            replacementRange: NSRange::new(NSNotFound as usize, 0)];
    }
    Ok(())
}

/// 在预编辑绘制后查询系统候选锚点（屏幕逻辑坐标），再经同一客户端提交。
///
/// # Safety
/// 与 [mark_text] 相同，视图必须在两次调用间保持存活。
pub unsafe fn commit_marked_text(ns_view: *mut c_void, text: &str) -> Result<ScreenRect> {
    let marker = super::super::main_thread()?;
    let view = unsafe { native_view(ns_view) }?;
    let range: NSRange = unsafe { msg_send![view, markedRange] };
    if range.location == NSNotFound as usize || range.length == 0 {
        return Err(AppError::internal("AppKit has no marked text"));
    }
    let rect: NSRect = unsafe {
        msg_send![view, firstRectForCharacterRange: range, actualRange: std::ptr::null_mut::<NSRange>()]
    };
    let still_marked: bool = unsafe {
        let _: () = msg_send![view, insertText: &*NSString::from_str(text),
            replacementRange: NSRange::new(NSNotFound as usize, 0)];
        msg_send![view, hasMarkedText]
    };
    if still_marked {
        return Err(AppError::internal(
            "AppKit retained marked text after commit",
        ));
    }
    Ok(from_native_rect(rect, primary_top(marker)?))
}
