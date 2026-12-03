//! AppKit owns the offered services and their delivery. This bridge owns only
//! the frozen file references and the lifetime of one system share picker.
use aether_core::{AppError, AppErrorKind, ObjectIdentity, Result};
use block2::RcBlock;
use objc2::{
    AnyThread, DefinedClass, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    runtime::ProtocolObject,
};
use objc2_app_kit::{
    NSSharingService, NSSharingServicePicker, NSSharingServicePickerDelegate, NSView,
};
use objc2_foundation::{
    NSArray, NSObject, NSObjectProtocol, NSPoint, NSRect, NSRectEdge, NSSize, NSTimer,
};
use std::{cell::RefCell, ffi::c_void, future::Future, path::PathBuf};

pub struct Selection(Vec<(PathBuf, bool)>);

impl Selection {
    /// Performs filesystem validation on the caller's worker thread. A stale
    /// selection fails as a whole instead of sharing a subset or a replacement.
    pub fn prepare(files: Vec<(PathBuf, ObjectIdentity)>) -> Result<Self> {
        if files.is_empty() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "No files selected",
            ));
        }
        let mut selected = Vec::with_capacity(files.len());
        for (path, expected) in files {
            if !path.is_absolute() {
                return Err(AppError::new(
                    AppErrorKind::InvalidPath,
                    "An absolute local path is required",
                ));
            }
            let actual = ObjectIdentity::read(&path)?;
            if !actual.same_object(&expected) {
                return Err(AppError::new(
                    AppErrorKind::Conflict,
                    "A selected file changed. Select the files again.",
                ));
            }
            let directory = std::fs::metadata(&path)
                .map_err(|error| super::io_error(error, &path))?
                .is_dir();
            if !selected.iter().any(|(existing, _)| existing == &path) {
                selected.push((path, directory));
            }
        }
        Ok(Self(selected))
    }
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind=MainThreadOnly]
    #[ivars=RefCell<Option<tokio::sync::oneshot::Sender<()>>>]
    struct SharePickerDelegate;
    unsafe impl NSObjectProtocol for SharePickerDelegate {}
    unsafe impl NSSharingServicePickerDelegate for SharePickerDelegate {
        #[unsafe(method(sharingServicePicker:didChooseSharingService:))]
        fn did_choose(&self, _picker: &NSSharingServicePicker, _service: Option<&NSSharingService>) {
            if let Some(send) = self.ivars().borrow_mut().take() {
                let _ = send.send(());
            }
        }

        #[cfg(feature = "test-support")]
        #[unsafe(method_id(sharingServicePicker:sharingServicesForItems:proposedSharingServices:))]
        unsafe fn proposed_services(
            &self,
            _picker: &NSSharingServicePicker,
            items: &NSArray,
            services: &NSArray<NSSharingService>,
        ) -> Retained<NSArray<NSSharingService>> {
            testing::record(items, services);
            services.retain()
        }
    }
);

/// Prepares on the main thread, then presents from the main run loop without
/// holding the caller's GPUI borrow or occupying its serial dispatch queue.
/// Completion means chosen or dismissed, not successful transmission.
///
/// # Safety
/// `ns_view` must be a live attached NSView from the original window. Prepare
/// and poll on the main thread. `point` uses GPUI's top-left viewport coordinates.
pub unsafe fn popup_for_view(
    ns_view: *mut c_void,
    selection: Selection,
    point: (f64, f64),
) -> impl Future<Output = Result<()>> + use<> {
    let prepared = (|| -> Result<_> {
        let marker = super::main_thread()?;
        let view = unsafe { ns_view.cast::<NSView>().as_ref() }.ok_or_else(|| {
            AppError::new(
                AppErrorKind::InvalidPath,
                "A live view is required for sharing",
            )
        })?;
        let window = view.window().ok_or_else(|| {
            AppError::new(
                AppErrorKind::Busy,
                "Share view is no longer attached to its window",
            )
        })?;
        let urls = selection
            .0
            .iter()
            .map(|(path, directory)| super::workspace::file_url_with_directory(path, *directory))
            .collect::<Result<Vec<_>>>()?;
        let objects = urls
            .iter()
            .map(|url| &**url as &objc2::runtime::AnyObject)
            .collect::<Vec<_>>();
        let urls = NSArray::from_slice(&objects);
        let picker = unsafe {
            NSSharingServicePicker::initWithItems(NSSharingServicePicker::alloc(), &urls)
        };
        let (send, receive) = tokio::sync::oneshot::channel();
        let allocated = SharePickerDelegate::alloc(marker).set_ivars(RefCell::new(Some(send)));
        let delegate: Retained<SharePickerDelegate> = unsafe { msg_send![super(allocated), init] };
        picker.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        let bounds = view.bounds();
        let x = point.0.clamp(0., bounds.size.width.max(0.));
        let y = point.1.clamp(0., bounds.size.height.max(0.));
        let y = if view.isFlipped() {
            y
        } else {
            bounds.size.height - y
        };
        let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(1., 1.));
        Ok((view.retain(), window, picker, delegate, receive, rect))
    })();
    async move {
        let (view, window, picker, delegate, receive, rect) = prepared?;
        let presented = picker.clone();
        let track = RcBlock::new(move |_| {
            if view.window().as_deref() != Some(&*window) {
                if let Some(send) = delegate.ivars().borrow_mut().take() {
                    let _ = send.send(());
                }
                return;
            }
            #[cfg(feature = "test-support")]
            {
                testing::SNAPSHOT
                    .with(|snapshot| *snapshot.borrow_mut() = (Vec::new(), Vec::new()));
                testing::ACTIVE.with(|active| *active.borrow_mut() = Some(presented.clone()));
            }
            presented.showRelativeToRect_ofView_preferredEdge(rect, &view, NSRectEdge::MinY);
        });
        let _timer =
            unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(0., false, &track) };
        receive.await.map_err(|error| {
            AppError::internal(format!("Share picker closed without a response: {error}"))
        })?;
        picker.setDelegate(None);
        #[cfg(feature = "test-support")]
        testing::ACTIVE.with(|active| active.borrow_mut().take());
        Ok(())
    }
}

#[cfg(feature = "test-support")]
pub mod testing {
    use super::*;

    thread_local! {
        pub(super) static ACTIVE: RefCell<Option<Retained<NSSharingServicePicker>>> = const { RefCell::new(None) };
        pub(super) static SNAPSHOT: RefCell<(Vec<PathBuf>, Vec<String>)> = const { RefCell::new((Vec::new(), Vec::new())) };
    }

    pub(super) fn record(items: &NSArray, services: &NSArray<NSSharingService>) {
        let paths = items
            .iter()
            .filter_map(|item| {
                item.downcast_ref::<objc2_foundation::NSURL>()
                    .and_then(|url| super::super::workspace::url_path(url).ok())
            })
            .collect();
        let titles = services
            .iter()
            .map(|service| service.title().to_string())
            .collect();
        SNAPSHOT.with(|snapshot| *snapshot.borrow_mut() = (paths, titles));
    }

    pub fn snapshot() -> (bool, Vec<PathBuf>, Vec<String>) {
        let open = ACTIVE.with(|active| active.borrow().is_some());
        SNAPSHOT.with(|snapshot| {
            let (paths, services) = snapshot.borrow().clone();
            (open, paths, services)
        })
    }

    pub fn delegate_attached() -> bool {
        ACTIVE.with(|active| {
            active
                .borrow()
                .as_ref()
                .is_some_and(|picker| picker.delegate().is_some())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_is_all_or_nothing_and_preserves_raw_paths() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("a file.txt");
        std::fs::write(&path, "fixture").unwrap();
        let identity = ObjectIdentity::read(&path).unwrap();
        assert!(Selection::prepare(vec![]).is_err());
        assert!(Selection::prepare(vec![(PathBuf::from("relative"), identity.clone())]).is_err());
        let prepared = Selection::prepare(vec![
            (path.clone(), identity.clone()),
            (path.clone(), identity.clone()),
        ])
        .unwrap();
        assert_eq!(prepared.0, vec![(path.clone(), false)]);
        std::fs::rename(&path, root.path().join("original.txt")).unwrap();
        std::fs::write(&path, "replacement").unwrap();
        assert!(Selection::prepare(vec![(path, identity)]).is_err());
    }

    #[test]
    fn missing_reference_does_not_share_the_remaining_files() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("file.txt");
        std::fs::write(&path, "fixture").unwrap();
        let identity = ObjectIdentity::read(&path).unwrap();
        assert!(Selection::prepare(vec![(root.path().join("missing.txt"), identity)]).is_err());
    }
}
