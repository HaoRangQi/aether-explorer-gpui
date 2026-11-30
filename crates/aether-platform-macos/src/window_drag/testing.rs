//! App-local input for the isolated native scenario; never posts system-wide input.
use super::*;
use objc2_app_kit::{NSApplication, NSEventModifierFlags};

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
