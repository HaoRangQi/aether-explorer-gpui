//! A native context menu projects the same action IDs used by GPUI controls.
use aether_core::{AppError, AppErrorKind, Result};
use block2::RcBlock;
use image::ImageEncoder;
use objc2::{
    AnyThread, DefinedClass, MainThreadOnly, Message, define_class, msg_send, rc::Retained, sel,
};
use objc2_app_kit::{NSFont, NSImage, NSMenu, NSMenuItem, NSView, NSWorkspace};
use objc2_foundation::{NSCopying, NSData, NSObject, NSObjectProtocol, NSSize, NSString, NSTimer};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    future::Future,
    path::PathBuf,
};

#[derive(Clone, Debug)]
pub struct MenuEntry {
    pub id: i64,
    /// An empty title creates a separator; its id is ignored.
    pub title: String,
    pub enabled: bool,
    pub icon_path: Option<PathBuf>,
    /// 标签的 sRGB 色点，优先于 icon_path。
    pub color_swatch: Option<u32>,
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
    unsafe {
        menu.setFont(Some(&NSFont::menuFontOfSize(12.)));
    }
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
        if let Some(rgb) = entry.color_swatch {
            let image = swatch_image(rgb)?;
            item.setImage(Some(&image));
        } else if let Some(path) = &entry.icon_path {
            let path = super::workspace::file_url(path)?.path().ok_or_else(|| {
                AppError::new(
                    AppErrorKind::InvalidPath,
                    "Menu icon path is not representable",
                )
            })?;
            let image = NSWorkspace::sharedWorkspace().iconForFile(&path).copy();
            image.setSize(NSSize::new(14., 14.));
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

fn swatch_pixels(rgb: u32) -> Vec<u8> {
    let mut pixels = vec![0; 32 * 32 * 4];
    let channels = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
    for y in 0..32 {
        for x in 0..32 {
            let distance = ((x as f32 + 0.5 - 16.).powi(2) + (y as f32 + 0.5 - 16.).powi(2)).sqrt();
            let offset = (y * 32 + x) * 4;
            pixels[offset..offset + 3].copy_from_slice(&channels);
            pixels[offset + 3] = ((11.5 - distance).clamp(0., 1.) * 255.).round() as u8;
        }
    }
    pixels
}

fn swatch_image(rgb: u32) -> Result<Retained<NSImage>> {
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(&swatch_pixels(rgb), 32, 32, image::ExtendedColorType::Rgba8)
        .map_err(|error| AppError::internal(format!("Unable to draw menu color: {error}")))?;
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png))
        .ok_or_else(|| AppError::internal("Unable to decode menu color"))?;
    image.setSize(NSSize::new(14., 14.));
    image.setTemplate(false);
    Ok(image)
}

/// Prepares an owned NSMenu at the current pointer position. Poll the returned
/// future on the main thread without holding UI state borrows: AppKit tracking
/// runs a nested event loop. Escape, clicking elsewhere, or an empty menu return
/// None. The view and its window stay retained until tracking ends.
///
/// # Safety
/// `ns_view` must be a live NSView attached to the calling window, obtained from
/// its AppKit raw window handle. Prepare and poll only on the main thread.
pub unsafe fn popup_for_view(
    ns_view: *mut c_void,
    entries: &[MenuEntry],
) -> impl Future<Output = Result<Option<i64>>> + use<> {
    let prepared = (|| -> Result<_> {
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
        Ok(Some((view.retain(), window, target, menu, position)))
    })();
    async move {
        let Some((view, _window, target, menu, position)) = prepared? else {
            return Ok(None);
        };
        let (send, receive) = tokio::sync::oneshot::channel();
        let send = RefCell::new(Some(send));
        let track = RcBlock::new(move |_| {
            let _keep_window_alive = &_window;
            #[cfg(feature = "test-support")]
            testing::ACTIVE.with(|active| *active.borrow_mut() = Some(menu.clone()));
            menu.popUpMenuPositioningItem_atLocation_inView(None, position, Some(&view));
            #[cfg(feature = "test-support")]
            testing::ACTIVE.with(|active| active.borrow_mut().take());
            if let Some(send) = send.borrow_mut().take() {
                let _ = send.send(target.ivars().get());
            }
        });
        // GPUI tasks run on the main dispatch queue; blocking that queue also
        // starves its nested menu loop. Start tracking from the main run loop.
        // The timer and its captured AppKit objects stay on that main run loop.
        let _timer =
            unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(0., false, &track) };
        receive.await.map_err(|error| {
            AppError::internal(format!("Native menu closed without a response: {error}"))
        })
    }
}

#[cfg(feature = "test-support")]
pub mod testing {
    use super::*;
    use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType};
    use objc2_foundation::NSPoint;

    thread_local! {
        pub(super) static ACTIVE: RefCell<Option<Retained<NSMenu>>> = const { RefCell::new(None) };
    }

    pub fn is_open() -> bool {
        ACTIVE.with(|active| active.borrow().is_some())
    }

    pub fn application_menu_enabled(title: &str) -> Result<Option<bool>> {
        fn find(menu: &NSMenu, title: &str) -> Option<bool> {
            menu.update();
            for index in 0..menu.numberOfItems() {
                let item = menu.itemAtIndex(index)?;
                if item.title().to_string() == title {
                    return Some(item.isEnabled());
                }
                if let Some(submenu) = item.submenu()
                    && let Some(enabled) = find(&submenu, title)
                {
                    return Some(enabled);
                }
            }
            None
        }
        let app = NSApplication::sharedApplication(super::super::main_thread()?);
        Ok(app.mainMenu().and_then(|menu| find(&menu, title)))
    }

    pub fn entries() -> Vec<(i64, bool)> {
        fn collect(menu: &NSMenu, parent_enabled: bool, entries: &mut Vec<(i64, bool)>) {
            for index in 0..menu.numberOfItems() {
                let item = menu.itemAtIndex(index).unwrap();
                let enabled = parent_enabled && item.isEnabled();
                entries.push((item.tag() as i64, enabled));
                if let Some(submenu) = item.submenu() {
                    collect(&submenu, enabled, entries);
                }
            }
        }
        let mut entries = vec![];
        if let Some(menu) = ACTIVE.with(|active| active.borrow().clone()) {
            collect(&menu, true, &mut entries);
        }
        entries
    }

    pub fn images() -> Vec<(i64, bool, bool)> {
        fn collect(menu: &NSMenu, images: &mut Vec<(i64, bool, bool)>) {
            for index in 0..menu.numberOfItems() {
                let Some(item) = menu.itemAtIndex(index) else {
                    continue;
                };
                let image = item.image();
                images.push((
                    item.tag() as i64,
                    image.is_some(),
                    image.is_some_and(|image| image.isTemplate()),
                ));
                if let Some(submenu) = item.submenu() {
                    collect(&submenu, images);
                }
            }
        }
        let mut images = vec![];
        if let Some(menu) = ACTIVE.with(|active| active.borrow().clone()) {
            collect(&menu, &mut images);
        }
        images
    }

    pub fn finish(action: Option<i64>) -> bool {
        let Some(menu) = ACTIVE.with(|active| active.borrow().clone()) else {
            return false;
        };
        fn select(menu: &NSMenu, id: i64) -> bool {
            for index in 0..menu.numberOfItems() {
                let Some(item) = menu.itemAtIndex(index) else {
                    continue;
                };
                if !item.isEnabled() {
                    continue;
                }
                if let Some(submenu) = item.submenu() {
                    if select(&submenu, id) {
                        return true;
                    }
                } else if item.tag() as i64 == id {
                    menu.performActionForItemAtIndex(index);
                    return true;
                }
            }
            false
        }
        let selected = action.is_none_or(|id| select(&menu, id));
        let app = NSApplication::sharedApplication(super::super::main_thread().unwrap());
        if action.is_some() {
            menu.cancelTrackingWithoutAnimation();
            #[allow(deprecated)]
            let wake = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
                NSEventType::ApplicationDefined, NSPoint::new(0., 0.), NSEventModifierFlags::empty(), 0.,
                app.keyWindow().map_or(0, |window| window.windowNumber()), None, 0, 0, 0,
            ).expect("app-local menu wake event");
            app.postEvent_atStart(&wake, false);
            return selected;
        }
        let escape = NSString::from_str("\u{1b}");
        #[allow(deprecated)]
        let event = NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
            NSEventType::KeyDown, NSPoint::new(0., 0.), NSEventModifierFlags::empty(), 0.,
            app.keyWindow().map_or(0, |window| window.windowNumber()), None,
            &escape, &escape, false, 53,
        ).expect("app-local Escape event");
        app.postEvent_atStart(&event, false);
        selected
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn color_swatch_uses_the_tag_rgb_and_transparent_rounded_edges() {
        let pixels = super::swatch_pixels(0xff5f56);
        assert_eq!(pixels.len(), 32 * 32 * 4);
        let center = (16 * 32 + 16) * 4;
        assert_eq!(&pixels[center..center + 4], &[0xff, 0x5f, 0x56, 255]);
        assert_eq!(pixels[3], 0);
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| pixel[3] > 0 && pixel[3] < 255)
        );
    }
}
