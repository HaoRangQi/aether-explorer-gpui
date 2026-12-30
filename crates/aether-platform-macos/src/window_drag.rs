//! Active, app-local mouse tracking and native window geometry. AppKit objects
//! and the monitor stay on the main thread; only plain geometry leaves it.

use aether_core::{AppError, AppErrorKind, Result};
use block2::RcBlock;
use objc2::{MainThreadMarker, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
    NSEvent, NSEventMask, NSEventType, NSScreen, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_core_graphics::CGEvent;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use std::{cell::RefCell, ffi::c_void, ptr::NonNull, rc::Rc, time::Duration};

#[cfg(feature = "test-support")]
pub mod testing;

/// 采用系统的双击时限，避免提前提交用户仍可完成的双击首击。
pub fn double_click_interval() -> Duration {
    Duration::from_secs_f64(NSEvent::doubleClickInterval())
}

/// A logical screen position measured from the primary screen's top-left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenPoint {
    pub x: f32,
    pub y: f32,
}

/// A logical screen rectangle measured from the primary screen's top-left.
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

#[derive(Default)]
struct DragQueue {
    samples: Vec<DragSample>,
    finished: bool,
}

impl DragQueue {
    fn record(&mut self, sample: DragSample) {
        if !self.finished {
            self.finished = sample.phase != DragPhase::Moved;
            self.samples.push(sample);
        }
    }
}

fn event_phase(event_type: NSEventType, key_code: u16) -> Option<DragPhase> {
    match event_type {
        NSEventType::LeftMouseDragged => Some(DragPhase::Moved),
        NSEventType::LeftMouseUp => Some(DragPhase::Released),
        NSEventType::KeyDown if key_code == 53 => Some(DragPhase::Cancelled),
        _ => None,
    }
}

fn drag_position(event: &NSEvent, primary_top: f64) -> ScreenPoint {
    // 拖动过程中窗口已在移动，不能把排队时的窗口内坐标再叠加到当前窗口原点。
    // Quartz 记录的是事件发生时的屏幕坐标，原点已在主屏左上角。
    if let Some(raw) = event.CGEvent() {
        let point = CGEvent::location(Some(&raw));
        return ScreenPoint {
            x: point.x as f32,
            y: point.y as f32,
        };
    }
    from_native_point(NSEvent::mouseLocation(), primary_top)
}

/// Owns one already-started left-button gesture. Create after the application's
/// drag threshold, drain from its main-thread update loop, and drop on every
/// completion/cancellation path. The monitor never calls application UI code.
/// Mouse events continue to AppKit/GPUI; Escape is consumed to cancel the drag.
///
/// This is an app-local monitor, not a global tap. The caller must cancel when
/// its source closes or the application loses its active drag session. Native
/// blocking window-drag loops should not be used with this tracker.
pub struct DragTracker {
    monitor: Retained<AnyObject>,
    _handler: RcBlock<dyn Fn(NonNull<NSEvent>) -> *mut NSEvent>,
    queue: Rc<RefCell<DragQueue>>,
    _main_thread: MainThreadMarker,
}

impl DragTracker {
    pub fn new() -> Result<Self> {
        let marker = super::main_thread()?;
        let primary_top = primary_top(marker)?;
        let queue = Rc::new(RefCell::new(DragQueue::default()));
        let tracked_queue = queue.clone();
        let handler = RcBlock::new(move |event: NonNull<NSEvent>| {
            // AppKit invokes a local monitor synchronously on its main thread.
            let native_event = unsafe { event.as_ref() };
            let event_type = native_event.r#type();
            let key_code = if event_type == NSEventType::KeyDown {
                native_event.keyCode()
            } else {
                0
            };
            let Some(phase) = event_phase(event_type, key_code) else {
                return event.as_ptr();
            };
            let position = if phase == DragPhase::Cancelled {
                from_native_point(NSEvent::mouseLocation(), primary_top)
            } else {
                drag_position(native_event, primary_top)
            };
            tracked_queue
                .borrow_mut()
                .record(DragSample { position, phase });
            if phase == DragPhase::Cancelled {
                std::ptr::null_mut()
            } else {
                event.as_ptr()
            }
        });
        let mask = NSEventMask::LeftMouseDragged | NSEventMask::LeftMouseUp | NSEventMask::KeyDown;
        // The handler returns the original live event or null for Escape.
        let monitor =
            unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &handler) }
                .ok_or_else(|| {
                    AppError::new(
                        AppErrorKind::Internal,
                        "Could not track the active window drag",
                    )
                })?;
        Ok(Self {
            monitor,
            _handler: handler,
            queue,
            _main_thread: marker,
        })
    }

    pub fn drain(&self) -> Vec<DragSample> {
        std::mem::take(&mut self.queue.borrow_mut().samples)
    }
}

impl Drop for DragTracker {
    fn drop(&mut self) {
        // The marker and Rc queue make this owner !Send/!Sync. Remove the
        // monitor before releasing its retained token, handler, and queue.
        unsafe { NSEvent::removeMonitor(&self.monitor) };
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowGeometry {
    pub frame: ScreenRect,
    /// The passed view's actual bounds in screen coordinates, including a
    /// full-size content view's titlebar area when AppKit exposes it there.
    pub content: ScreenRect,
    pub window_number: isize,
    pub fullscreen: bool,
}

fn primary_top(marker: MainThreadMarker) -> Result<f64> {
    // NSScreen.mainScreen follows keyboard focus; screens[0] is the primary
    // display that defines AppKit's global coordinate origin.
    NSScreen::screens(marker)
        .firstObject()
        .map(|screen| screen.frame().max().y)
        .ok_or_else(|| AppError::new(AppErrorKind::Busy, "No native screen is available"))
}

pub fn current_pointer() -> Result<ScreenPoint> {
    let marker = super::main_thread()?;
    Ok(from_native_point(
        NSEvent::mouseLocation(),
        primary_top(marker)?,
    ))
}

/// Reads native geometry without retaining the caller's view.
///
/// # Safety
/// `ns_view` must be a live NSView attached to the calling window. Call on the
/// main thread and keep the view and window alive for the duration of the call.
pub unsafe fn view_geometry(ns_view: *mut c_void) -> Result<WindowGeometry> {
    let marker = super::main_thread()?;
    let view = unsafe { native_view(ns_view) }?;
    let window = view_window(view)?;
    let primary_top = primary_top(marker)?;
    let content = window.convertRectToScreen(view.convertRect_toView(view.bounds(), None));
    Ok(WindowGeometry {
        frame: from_native_rect(window.frame(), primary_top),
        content: from_native_rect(content, primary_top),
        window_number: window.windowNumber(),
        fullscreen: window.styleMask().contains(NSWindowStyleMask::FullScreen),
    })
}

/// Moves/resizes the attached window immediately, without a native drag loop.
/// Callers preserve the window's minimum size and fullscreen rules.
///
/// # Safety
/// `ns_view` must be a live, attached NSView on the main thread, and both view
/// and window must remain alive for the duration of the call.
pub unsafe fn set_frame(ns_view: *mut c_void, frame: ScreenRect) -> Result<()> {
    let marker = super::main_thread()?;
    let window = view_window(unsafe { native_view(ns_view) }?)?;
    window.setFrame_display(to_native_rect(frame, primary_top(marker)?), true);
    Ok(())
}

/// Makes a preview window ignore mouse input; the caller restores the setting
/// before reusing that window for interactive content.
///
/// # Safety
/// `ns_view` must be a live, attached NSView on the main thread, and both view
/// and window must remain alive for the duration of the call.
pub unsafe fn set_mouse_passthrough(ns_view: *mut c_void, passthrough: bool) -> Result<()> {
    super::main_thread()?;
    view_window(unsafe { native_view(ns_view) }?)?.setIgnoresMouseEvents(passthrough);
    Ok(())
}

unsafe fn native_view<'a>(ns_view: *mut c_void) -> Result<&'a NSView> {
    unsafe { ns_view.cast::<NSView>().as_ref() }.ok_or_else(|| {
        AppError::new(
            AppErrorKind::InvalidPath,
            "A live native window view is required",
        )
    })
}

fn view_window(view: &NSView) -> Result<Retained<NSWindow>> {
    view.window().ok_or_else(|| {
        AppError::new(
            AppErrorKind::Busy,
            "Native view is not attached to a window",
        )
    })
}

/// Returns the frontmost hit-testable native window, including other apps.
/// Only the explicitly excluded windows are skipped; an unrelated app window
/// therefore blocks the application's lower windows as it does a real click.
pub fn window_at_point(point: ScreenPoint, excluding: &[isize]) -> Result<Option<isize>> {
    let marker = super::main_thread()?;
    let native_point = to_native_point(point, primary_top(marker)?);
    let mut below = 0;
    loop {
        let number =
            NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(native_point, below, marker);
        if number <= 0 {
            return Ok(None);
        }
        if number == below {
            return Err(AppError::new(
                AppErrorKind::Busy,
                "Native window order changed during hit testing",
            ));
        }
        if !excluding.contains(&number) {
            return Ok(Some(number));
        }
        below = number;
    }
}

/// Places a frame in the work area of the screen containing the pointer.
/// The primary display is used when the supplied point lies outside all
/// attached screens. Logical size is preserved even on a smaller display.
pub fn clamp_frame_to_visible_screen(
    frame: ScreenRect,
    pointer: ScreenPoint,
) -> Result<ScreenRect> {
    let marker = super::main_thread()?;
    let screens = NSScreen::screens(marker);
    let primary = screens
        .firstObject()
        .ok_or_else(|| AppError::new(AppErrorKind::Busy, "No native screen is available"))?;
    let primary_top = primary.frame().max().y;
    let native_point = to_native_point(pointer, primary_top);
    let screen = screens
        .iter()
        .find(|screen| {
            let frame = screen.frame();
            native_point.x >= frame.origin.x
                && native_point.y >= frame.origin.y
                && native_point.x < frame.max().x
                && native_point.y < frame.max().y
        })
        .unwrap_or(primary);
    Ok(clamp_frame(
        frame,
        from_native_rect(screen.visibleFrame(), primary_top),
    ))
}

fn from_native_point(point: NSPoint, primary_top: f64) -> ScreenPoint {
    ScreenPoint {
        x: point.x as f32,
        y: (primary_top - point.y) as f32,
    }
}

fn to_native_point(point: ScreenPoint, primary_top: f64) -> NSPoint {
    NSPoint::new(f64::from(point.x), primary_top - f64::from(point.y))
}

fn from_native_rect(rect: NSRect, primary_top: f64) -> ScreenRect {
    ScreenRect {
        x: rect.origin.x as f32,
        y: (primary_top - rect.origin.y - rect.size.height) as f32,
        width: rect.size.width as f32,
        height: rect.size.height as f32,
    }
}

fn to_native_rect(rect: ScreenRect, primary_top: f64) -> NSRect {
    NSRect::new(
        NSPoint::new(
            f64::from(rect.x),
            primary_top - f64::from(rect.y) - f64::from(rect.height),
        ),
        NSSize::new(f64::from(rect.width), f64::from(rect.height)),
    )
}

/// Moves a frame into a work area without changing its size. An oversized frame
/// is pinned to the work area's top-left, keeping its titlebar reachable.
pub fn clamp_frame(frame: ScreenRect, work_area: ScreenRect) -> ScreenRect {
    ScreenRect {
        x: frame.x.clamp(
            work_area.x,
            work_area.x + (work_area.width - frame.width).max(0.0),
        ),
        y: frame.y.clamp(
            work_area.y,
            work_area.y + (work_area.height - frame.height).max(0.0),
        ),
        ..frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_foundation::NSSize;

    #[test]
    fn window_drag_uses_recorded_screen_coordinates_for_move_and_release() {
        use objc2_core_graphics::{CGEventType, CGMouseButton};

        for kind in [CGEventType::LeftMouseDragged, CGEventType::LeftMouseUp] {
            let location = NSPoint::new(-345.5, 172.25);
            let raw = CGEvent::new_mouse_event(None, kind, location, CGMouseButton::Left).unwrap();
            let event = NSEvent::eventWithCGEvent(&raw).unwrap();
            assert_eq!(
                drag_position(&event, 900.),
                ScreenPoint {
                    x: -345.5,
                    y: 172.25
                }
            );
        }
    }

    #[test]
    fn window_drag_queues_only_one_terminal_sample() {
        for phase in [DragPhase::Released, DragPhase::Cancelled] {
            let moved = DragSample {
                position: ScreenPoint { x: 12.0, y: 34.0 },
                phase: DragPhase::Moved,
            };
            let terminal = DragSample { phase, ..moved };
            let mut queue = DragQueue::default();
            queue.record(moved);
            queue.record(terminal);
            queue.record(moved);
            queue.record(terminal);
            assert_eq!(std::mem::take(&mut queue.samples), vec![moved, terminal]);
            queue.record(moved);
            assert!(queue.samples.is_empty());
        }
    }

    #[test]
    fn window_drag_classifies_left_drag_release_and_escape_only() {
        assert_eq!(
            event_phase(NSEventType::LeftMouseDragged, 0),
            Some(DragPhase::Moved)
        );
        assert_eq!(
            event_phase(NSEventType::LeftMouseUp, 0),
            Some(DragPhase::Released)
        );
        assert_eq!(
            event_phase(NSEventType::KeyDown, 53),
            Some(DragPhase::Cancelled)
        );
        assert_eq!(event_phase(NSEventType::KeyDown, 12), None);
        assert_eq!(event_phase(NSEventType::RightMouseUp, 0), None);
    }

    #[test]
    fn window_drag_points_use_primary_top_including_upper_and_left_screens() {
        let point = NSPoint::new(-1200.5, 1400.25);
        let logical = ScreenPoint {
            x: -1200.5,
            y: -500.25,
        };
        assert_eq!(from_native_point(point, 900.0), logical);
        assert_eq!(to_native_point(logical, 900.0), point);
    }

    #[test]
    fn window_drag_rectangles_flip_the_top_edge_without_scaling_points() {
        let rect = NSRect::new(NSPoint::new(-1600.5, 1000.25), NSSize::new(1440.0, 900.0));
        let logical = ScreenRect {
            x: -1600.5,
            y: -1000.25,
            width: 1440.0,
            height: 900.0,
        };
        assert_eq!(from_native_rect(rect, 900.0), logical);
        assert_eq!(to_native_rect(logical, 900.0), rect);
    }

    #[test]
    fn window_drag_clamp_keeps_an_in_bounds_frame_unchanged() {
        let frame = ScreenRect {
            x: 120.0,
            y: 80.0,
            width: 900.0,
            height: 600.0,
        };
        let work_area = ScreenRect {
            x: 0.0,
            y: 25.0,
            width: 1440.0,
            height: 835.0,
        };
        assert_eq!(clamp_frame(frame, work_area), frame);
    }

    #[test]
    fn window_drag_clamp_uses_the_selected_secondary_work_area() {
        let frame = ScreenRect {
            x: -100.0,
            y: -1000.0,
            width: 900.0,
            height: 600.0,
        };
        let work_area = ScreenRect {
            x: -1600.0,
            y: -875.0,
            width: 1600.0,
            height: 835.0,
        };
        assert_eq!(
            clamp_frame(frame, work_area),
            ScreenRect {
                x: -900.0,
                y: -875.0,
                ..frame
            }
        );
    }

    #[test]
    fn window_drag_clamp_preserves_oversized_minimum_window_dimensions() {
        let frame = ScreenRect {
            x: 200.0,
            y: 200.0,
            width: 900.0,
            height: 600.0,
        };
        let work_area = ScreenRect {
            x: -800.0,
            y: 25.0,
            width: 800.0,
            height: 560.0,
        };
        assert_eq!(
            clamp_frame(frame, work_area),
            ScreenRect {
                x: -800.0,
                y: 25.0,
                ..frame
            }
        );
    }
}
