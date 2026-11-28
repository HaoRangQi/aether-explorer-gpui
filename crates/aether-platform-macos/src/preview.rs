use aether_core::{AppError, AppErrorKind, Result};
use objc2::{
    msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use std::{
    ffi::c_void,
    marker::PhantomData,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    rc::Rc,
};

#[link(name = "PDFKit", kind = "framework")]
unsafe extern "C" {}
#[link(name = "AVKit", kind = "framework")]
unsafe extern "C" {}
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {}
#[link(name = "Quartz", kind = "framework")]
unsafe extern "C" {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    Pdf,
    Media,
    QuickLook,
}

/// Owns native content only. GPUI owns frame/superview/layout. No Send or Sync:
/// create, attach, playback and drop all belong to the main thread.
pub struct NativePreview {
    view: Retained<AnyObject>,
    player: Option<Retained<AnyObject>>,
    pub kind: PreviewKind,
    _main_thread: PhantomData<Rc<()>>,
}

impl NativePreview {
    pub fn load(path: &Path, kind: PreviewKind) -> Result<Self> {
        super::main_thread()?;
        std::fs::metadata(path).map_err(|e| super::io_error(e, path))?;
        let url = super::workspace::file_url(path)?;
        let class_name = match kind {
            PreviewKind::Pdf => c"PDFView",
            PreviewKind::Media => c"AVPlayerView",
            PreviewKind::QuickLook => c"QLPreviewView",
        };
        let class = AnyClass::get(class_name).ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "Native preview framework is unavailable",
            )
        })?;
        let frame = NSRect::new(NSPoint::new(0., 0.), NSSize::new(640., 480.));
        let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
        let view: Option<Retained<AnyObject>> = unsafe { msg_send![allocated,initWithFrame:frame] };
        let view = view.ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "Native preview view could not initialize",
            )
        })?;
        let mut player = None;
        match kind {
            PreviewKind::Pdf => {
                let class = AnyClass::get(c"PDFDocument").ok_or_else(|| {
                    AppError::new(AppErrorKind::Unsupported, "PDFKit is unavailable")
                })?;
                let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
                let document: Option<Retained<AnyObject>> =
                    unsafe { msg_send![allocated,initWithURL:&*url] };
                let document = document.ok_or_else(|| {
                    AppError::new(
                        AppErrorKind::InvalidPath,
                        "PDF document could not be opened",
                    )
                })?;
                unsafe {
                    let _: () = msg_send![&*view,setDocument:&*document];
                    let _: () = msg_send![&*view,setAutoScales:true];
                }
            }
            PreviewKind::Media => {
                let class = AnyClass::get(c"AVPlayer").ok_or_else(|| {
                    AppError::new(AppErrorKind::Unsupported, "AVFoundation is unavailable")
                })?;
                let native: Retained<AnyObject> = unsafe { msg_send![class,playerWithURL:&*url] };
                unsafe {
                    let _: () = msg_send![&*view,setPlayer:&*native];
                    let _: () = msg_send![&*view,setControlsStyle:1isize];
                }
                player = Some(native);
            }
            PreviewKind::QuickLook => unsafe {
                let _: () = msg_send![&*view,setPreviewItem:&*url];
                let _: () = msg_send![&*view,setAutostarts:false];
            },
        }
        Ok(Self {
            view,
            player,
            kind,
            _main_thread: PhantomData,
        })
    }

    /// The caller must keep this owner alive while its NativeView is attached.
    pub fn view_ptr(&self) -> *mut c_void {
        Retained::as_ptr(&self.view).cast_mut().cast()
    }
    pub fn play(&self) -> Result<()> {
        super::main_thread()?;
        if let Some(player) = &self.player {
            unsafe {
                let _: () = msg_send![&**player, play];
            }
        }
        Ok(())
    }
    pub fn pause(&self) -> Result<()> {
        super::main_thread()?;
        if let Some(player) = &self.player {
            unsafe {
                let _: () = msg_send![&**player, pause];
            }
        }
        Ok(())
    }
}

impl Drop for NativePreview {
    fn drop(&mut self) {
        // !Send owner ensures this executes on its creating main thread.
        unsafe {
            match self.kind {
                PreviewKind::Media => {
                    if let Some(player) = &self.player {
                        let _: () = msg_send![&**player, pause];
                    }
                    let _: () = msg_send![&*self.view,setPlayer:std::ptr::null::<AnyObject>()];
                }
                PreviewKind::Pdf => {
                    let _: () = msg_send![&*self.view,setDocument:std::ptr::null::<AnyObject>()];
                }
                PreviewKind::QuickLook => {
                    let _: () = msg_send![&*self.view,setPreviewItem:std::ptr::null::<AnyObject>()];
                }
            }
        }
    }
}

pub struct QuickLookSession(Child);
impl QuickLookSession {
    pub fn show(paths: &[PathBuf]) -> Result<Self> {
        if paths.is_empty() || paths.iter().any(|p| !p.is_absolute() || !p.exists()) {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Quick Look requires existing local files",
            ));
        }
        let child = Command::new("/usr/bin/qlmanage")
            .arg("-p")
            .args(paths)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))?;
        Ok(Self(child))
    }
    pub fn is_open(&mut self) -> Result<bool> {
        self.0
            .try_wait()
            .map(|exit| exit.is_none())
            .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))
    }
    pub fn close(&mut self) -> Result<()> {
        if self.is_open()? {
            self.0
                .kill()
                .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))?;
            self.0
                .wait()
                .map_err(|e| AppError::new(AppErrorKind::Internal, e.to_string()))?;
        }
        Ok(())
    }
}
impl Drop for QuickLookSession {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
