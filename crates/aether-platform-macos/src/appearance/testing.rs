//! 隔离原生场景读取生产 owner 的普通值，不创建第二个 effect owner。
use super::*;
use std::cell::Cell;
use std::sync::{
    Arc, Weak,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailurePoint {
    Appearance,
    Attach,
}

thread_local! {
    static SYSTEM_OVERRIDE: Cell<Option<SystemAppearance>> = const { Cell::new(None) };
}

pub fn set_system_override(appearance: Option<SystemAppearance>) {
    SYSTEM_OVERRIDE.with(|value| value.set(appearance));
}

pub(super) fn system_override() -> Option<SystemAppearance> {
    SYSTEM_OVERRIDE.with(Cell::get)
}

pub fn post_accessibility_notification() {
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    unsafe {
        center.postNotificationName_object(
            &NSString::from_str("NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification"),
            None,
        );
    }
}

pub fn post_accessibility_notification_background() -> std::thread::JoinHandle<()> {
    std::thread::spawn(|| objc2::rc::autoreleasepool(|_| post_accessibility_notification()))
}

struct DeliveryCounts {
    count: AtomicU64,
    main_thread: AtomicBool,
}

pub(super) struct ObserverDelivery {
    counts: Arc<DeliveryCounts>,
    _lifetime: Arc<()>,
}
impl ObserverDelivery {
    pub fn record(&self) {
        self.counts.count.fetch_add(1, Ordering::Relaxed);
        if objc2::MainThreadMarker::new().is_none() {
            self.counts.main_thread.store(false, Ordering::Relaxed);
        }
    }
}

#[derive(Clone)]
pub struct ObserverProbe {
    counts: Arc<DeliveryCounts>,
    lifetime: Weak<()>,
}
#[derive(Clone, Debug, serde::Serialize)]
pub struct ObserverSnapshot {
    pub delivery_count: u64,
    pub all_main_thread: bool,
    pub capture_released: bool,
}
impl ObserverProbe {
    pub(super) fn new() -> (Self, ObserverDelivery) {
        let counts = Arc::new(DeliveryCounts {
            count: AtomicU64::new(0),
            main_thread: AtomicBool::new(true),
        });
        let lifetime = Arc::new(());
        (
            Self {
                counts: counts.clone(),
                lifetime: Arc::downgrade(&lifetime),
            },
            ObserverDelivery {
                counts,
                _lifetime: lifetime,
            },
        )
    }
    pub fn snapshot(&self) -> ObserverSnapshot {
        ObserverSnapshot {
            delivery_count: self.counts.count.load(Ordering::Relaxed),
            all_main_thread: self.counts.main_thread.load(Ordering::Relaxed),
            capture_released: self.lifetime.upgrade().is_none(),
        }
    }
}

/// # Safety
/// 只接受隔离测试窗口仍存活的 NSView；在主线程创建 owner 之前设置真实初态。
pub unsafe fn seed_window_background(ns_view: *mut c_void) -> Result<()> {
    super::super::main_thread()?;
    let view = unsafe { ns_view.cast::<AnyObject>().as_ref() }
        .ok_or_else(|| AppError::internal("Native test view missing"))?;
    let window: Retained<AnyObject> = unsafe { msg_send![view, window] };
    unsafe {
        let color: Retained<AnyObject> = msg_send![AnyClass::get(c"NSColor").unwrap(), colorWithSRGBRed:0.23f64, green:0.31f64, blue:0.41f64, alpha:1.0f64];
        let _: () = msg_send![&*window, setOpaque:true];
        let _: () = msg_send![&*window, setBackgroundColor:&*color];
    }
    Ok(())
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct NativeSnapshot {
    pub window: usize,
    pub content: usize,
    pub original_content: usize,
    pub first_responder: usize,
    pub effect: Option<usize>,
    pub effect_frame: Option<[f64; 4]>,
    pub content_frame: [f64; 4],
    pub same_parent: bool,
    pub effect_index: Option<usize>,
    pub content_index: Option<usize>,
    pub opaque: bool,
    pub original_opaque: bool,
    pub background: String,
    pub original_background: String,
    pub background_restored: bool,
    pub system_revision: u64,
}

fn identity(value: &AnyObject) -> usize {
    value as *const AnyObject as usize
}
fn frame(value: &AnyObject) -> [f64; 4] {
    let frame: NSRect = unsafe { msg_send![value, frame] };
    [
        frame.origin.x,
        frame.origin.y,
        frame.size.width,
        frame.size.height,
    ]
}
fn description(value: &AnyObject) -> String {
    let text: Retained<NSString> = unsafe { msg_send![value, description] };
    text.to_string()
}

impl WindowEffects {
    pub fn testing_set_effect_hidden(&self, hidden: bool) {
        if let Some(effect) = self.effect.as_ref() {
            unsafe {
                let _: () = msg_send![&**effect, setHidden:hidden];
            }
        }
    }
    pub fn testing_observer(&self) -> ObserverProbe {
        self.accessibility.testing_probe()
    }
    pub fn testing_fail_next(&mut self, failure: FailurePoint) {
        self.failure.set(Some(failure));
    }
    pub(super) fn fail_at(&self, failure: FailurePoint) -> bool {
        if self.failure.get() == Some(failure) {
            self.failure.set(None);
            true
        } else {
            false
        }
    }
    pub fn testing_snapshot(&self) -> NativeSnapshot {
        let content: Retained<AnyObject> = unsafe { msg_send![&*self.window, contentView] };
        let responder: Option<Retained<AnyObject>> =
            unsafe { msg_send![&*self.window, firstResponder] };
        let parent: Option<Retained<AnyObject>> = unsafe { msg_send![&*content, superview] };
        let effect_parent: Option<Retained<AnyObject>> = self
            .effect
            .as_ref()
            .and_then(|effect| unsafe { msg_send![&**effect, superview] });
        let children: Option<Retained<NSArray<AnyObject>>> = parent
            .as_ref()
            .map(|parent| unsafe { msg_send![&**parent, subviews] });
        let index = |value: &AnyObject| {
            children.as_ref().and_then(|children| {
                children
                    .iter()
                    .position(|child| identity(&child) == identity(value))
            })
        };
        let background: Retained<AnyObject> = unsafe { msg_send![&*self.window, backgroundColor] };
        NativeSnapshot {
            window: identity(&self.window),
            content: identity(&content),
            original_content: identity(&self.content),
            first_responder: responder
                .as_ref()
                .map_or(0, |responder| identity(responder)),
            effect: self.effect.as_ref().map(|effect| identity(effect)),
            effect_frame: self.effect.as_ref().map(|effect| frame(effect)),
            content_frame: frame(&content),
            same_parent: parent
                .as_ref()
                .zip(effect_parent.as_ref())
                .is_some_and(|(a, b)| identity(a) == identity(b)),
            effect_index: self.effect.as_ref().and_then(|effect| index(effect)),
            content_index: index(&content),
            opaque: unsafe { msg_send![&*self.window, isOpaque] },
            original_opaque: self.original_opaque,
            background: description(&background),
            original_background: description(&self.original_background),
            background_restored: unsafe {
                msg_send![&*background, isEqual:&*self.original_background]
            },
            system_revision: self.system_revision(),
        }
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct NativeWindowState {
    pub content: usize,
    pub first_responder: usize,
    pub visible: bool,
    pub occlusion_state: usize,
    pub app_active: bool,
    pub activation_policy: isize,
    pub opaque: bool,
    pub background: String,
}

/// # Safety
/// 只读取隔离测试窗口仍存活的 NSView，并且只能在主线程调用。
pub unsafe fn window_state(ns_view: *mut c_void) -> Result<NativeWindowState> {
    let marker = super::super::main_thread()?;
    let view = unsafe { ns_view.cast::<AnyObject>().as_ref() }
        .ok_or_else(|| AppError::internal("Native test view missing"))?;
    let window: Retained<AnyObject> = unsafe { msg_send![view, window] };
    let content: Retained<AnyObject> = unsafe { msg_send![&*window, contentView] };
    let responder: Option<Retained<AnyObject>> = unsafe { msg_send![&*window, firstResponder] };
    let background: Retained<AnyObject> = unsafe { msg_send![&*window, backgroundColor] };
    let application = NSApplication::sharedApplication(marker);
    Ok(NativeWindowState {
        content: identity(&content),
        first_responder: responder.as_ref().map_or(0, |value| identity(value)),
        visible: unsafe { msg_send![&*window, isVisible] },
        occlusion_state: unsafe { msg_send![&*window, occlusionState] },
        app_active: application.isActive(),
        activation_policy: unsafe { msg_send![&*application, activationPolicy] },
        opaque: unsafe { msg_send![&*window, isOpaque] },
        background: description(&background),
    })
}

/// 仅测试应用自己的已知网格背景窗，用来判断原生玻璃是否真实采样；不是产品输入。
pub struct NativeBackdrop {
    window: Retained<AnyObject>,
}
impl NativeBackdrop {
    /// # Safety
    /// ns_view 必须来自隔离 Explorer 的存活窗口；不得传入其他应用窗口。
    pub unsafe fn behind(ns_view: *mut c_void, image: &std::path::Path) -> Result<Self> {
        super::super::main_thread()?;
        let view = unsafe { ns_view.cast::<AnyObject>().as_ref() }
            .ok_or_else(|| AppError::internal("Native test view missing"))?;
        let owner: Retained<AnyObject> = unsafe { msg_send![view, window] };
        let frame: NSRect = unsafe { msg_send![&*owner, frame] };
        let allocated: Allocated<AnyObject> =
            unsafe { msg_send![AnyClass::get(c"NSWindow").unwrap(), alloc] };
        let window: Retained<AnyObject> = unsafe {
            msg_send![allocated, initWithContentRect:frame, styleMask:0usize, backing:2usize, defer:false]
        };
        let allocated: Allocated<AnyObject> =
            unsafe { msg_send![AnyClass::get(c"NSImage").unwrap(), alloc] };
        let image: Retained<AnyObject> = unsafe {
            msg_send![allocated, initWithContentsOfFile:&*NSString::from_str(&image.to_string_lossy())]
        };
        let allocated: Allocated<AnyObject> =
            unsafe { msg_send![AnyClass::get(c"NSImageView").unwrap(), alloc] };
        let image_view: Retained<AnyObject> = unsafe {
            msg_send![allocated, initWithFrame:NSRect::new(objc2_foundation::NSPoint::new(0., 0.), frame.size)]
        };
        unsafe {
            let _: () = msg_send![&*image_view, setImage:&*image];
            let _: () = msg_send![&*image_view, setImageScaling:1isize];
            let _: () = msg_send![&*window, setReleasedWhenClosed:false];
            let _: () = msg_send![&*window, setIgnoresMouseEvents:true];
            let _: () = msg_send![&*window, setContentView:&*image_view];
            let number: isize = msg_send![&*owner, windowNumber];
            let _: () = msg_send![&*window, orderWindow:-1isize, relativeTo:number];
        }
        Ok(Self { window })
    }
}
impl Drop for NativeBackdrop {
    fn drop(&mut self) {
        unsafe {
            let _: () = msg_send![&*self.window, close];
        }
    }
}
