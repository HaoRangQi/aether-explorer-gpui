//! A native context menu projects the same action IDs used by GPUI controls.
use aether_core::{AppError, AppErrorKind, Result};
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{NSMenu, NSMenuItem, NSView, NSWorkspace};
use objc2_foundation::{NSCopying, NSObject, NSObjectProtocol, NSSize, NSString};
use std::{cell::Cell, ffi::c_void, path::PathBuf};

#[derive(Clone, Debug)]
pub struct MenuEntry {
    pub id: i64,
    /// An empty title creates a separator; its id is ignored.
    pub title: String,
    pub enabled: bool,
    pub icon_path: Option<PathBuf>,
    pub children: Vec<MenuEntry>,
}

define_class!(
    #[unsafe(super=NSObject)]
    #[thread_kind=MainThreadOnly]
    #[ivars=Cell<Option<i64>>]
    struct ContextMenuTarget;
    unsafe impl NSObjectProtocol for ContextMenuTarget {}
    impl ContextMenuTarget {
        #[unsafe(method(aetherContextAction:))]
        fn choose(&self, sender: &NSMenuItem) {
            if sender.isEnabled() && sender.submenu().is_none() {
                self.ivars().set(Some(sender.tag() as i64));
            }
        }
    }
);

fn build(entries: &[MenuEntry], target: &ContextMenuTarget) -> Result<Retained<NSMenu>> {
    let marker = super::main_thread()?;
    let menu = NSMenu::initWithTitle(NSMenu::alloc(marker), &NSString::new());
    menu.setAutoenablesItems(false);
    menu.setAllowsContextMenuPlugIns(false);
    for entry in entries {
        if entry.title.is_empty() {
            menu.addItem(&NSMenuItem::separatorItem(marker));
            continue;
        }
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(marker),
                &NSString::from_str(&entry.title),
                Some(sel!(aetherContextAction:)),
                &NSString::new(),
            )
        };
        item.setTag(entry.id as isize);
        item.setEnabled(entry.enabled);
        if let Some(path) = &entry.icon_path {
            let path = super::workspace::file_url(path)?.path().ok_or_else(|| {
                AppError::new(
                    AppErrorKind::InvalidPath,
                    "Menu icon path is not representable",
                )
            })?;
            let image = NSWorkspace::sharedWorkspace().iconForFile(&path).copy();
            image.setSize(NSSize::new(16., 16.));
            item.setImage(Some(&image));
        }
        unsafe {
            item.setTarget(Some(target));
        }
        if !entry.children.is_empty() {
            let submenu = build(&entry.children, target)?;
            item.setSubmenu(Some(&submenu));
        }
        menu.addItem(&item);
    }
    Ok(menu)
}

/// Tracks a real NSMenu at the current pointer position and returns the selected
/// action ID. Escape, clicking elsewhere, or an empty menu return None. Tracking
/// is synchronous on the AppKit thread; dispatch the returned ID through the
/// existing UI action handler only after this function returns.
///
/// # Safety
/// `ns_view` must be a live NSView attached to the calling window, obtained from
/// its AppKit raw window handle. Call from the main thread and keep that window
/// alive for the duration of native menu tracking.
pub unsafe fn popup_for_view(ns_view: *mut c_void, entries: &[MenuEntry]) -> Result<Option<i64>> {
    let marker = super::main_thread()?;
    if entries.is_empty() {
        return Ok(None);
    }
    let view = unsafe { ns_view.cast::<NSView>().as_ref() }.ok_or_else(|| {
        AppError::new(
            AppErrorKind::InvalidPath,
            "A live native view is required for a context menu",
        )
    })?;
    let window = view.window().ok_or_else(|| {
        AppError::new(
            AppErrorKind::Busy,
            "Context menu view is not attached to a window",
        )
    })?;
    let allocated = ContextMenuTarget::alloc(marker).set_ivars(Cell::new(None));
    let target: Retained<ContextMenuTarget> = unsafe { msg_send![super(allocated), init] };
    let menu = build(entries, &target)?;
    let position = view.convertPoint_fromView(window.mouseLocationOutsideOfEventStream(), None);
    menu.popUpMenuPositioningItem_atLocation_inView(None, position, Some(view));
    Ok(target.ivars().get())
}
