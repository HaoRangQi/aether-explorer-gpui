use aether_core::{AppError, Result};
use block2::RcBlock;
#[cfg(feature = "test-support")]
use objc2::Message;
use objc2_app_kit::{NSApplication, NSOpenPanel, NSSavePanel};
use objc2_foundation::{NSArray, NSString};
use std::path::{Path, PathBuf};
use std::{cell::RefCell, future::Future};

pub fn choose_directory(
    initial: Option<&Path>,
) -> impl Future<Output = Result<Option<PathBuf>>> + use<> {
    #[cfg(feature = "test-support")]
    let fixture = testing::NEXT_DIRECTORY.with(|next| next.borrow_mut().take());
    let panel = (|| -> Result<_> {
        let marker = super::main_thread()?;
        let panel = NSOpenPanel::openPanel(marker);
        panel.setCanChooseDirectories(true);
        panel.setCanChooseFiles(false);
        panel.setAllowsMultipleSelection(false);
        if let Some(path) = initial {
            let url = super::workspace::file_url(path)?;
            panel.setDirectoryURL(Some(&url));
        }
        Ok(panel)
    })();
    async move {
        #[cfg(feature = "test-support")]
        if let Some(directory) = fixture {
            return Ok(directory);
        }
        let panel = panel?;
        let selected = panel.clone();
        present(&panel, move |response| {
            if response != 1 {
                return Ok(None);
            }
            selected
                .URL()
                .map(|url| super::workspace::url_path(&url))
                .transpose()
        })
        .await
    }
}

pub fn choose_files(
    multiple: bool,
    extensions: &[&str],
) -> impl Future<Output = Result<Vec<PathBuf>>> + use<> {
    #[cfg(feature = "test-support")]
    let fixture = testing::NEXT_FILES.with(|next| next.borrow_mut().take());
    let panel = (|| -> Result<_> {
        let marker = super::main_thread()?;
        let panel = NSOpenPanel::openPanel(marker);
        panel.setCanChooseFiles(true);
        panel.setCanChooseDirectories(false);
        panel.setAllowsMultipleSelection(multiple);
        if !extensions.is_empty() {
            let strings: Vec<_> = extensions.iter().map(|s| NSString::from_str(s)).collect();
            #[allow(deprecated)]
            panel.setAllowedFileTypes(Some(&NSArray::from_retained_slice(&strings)));
        }
        Ok(panel)
    })();
    async move {
        #[cfg(feature = "test-support")]
        if let Some(files) = fixture {
            return Ok(files);
        }
        let panel = panel?;
        let selected = panel.clone();
        present(&panel, move |response| {
            if response != 1 {
                return Ok(Vec::new());
            }
            selected
                .URLs()
                .iter()
                .map(|url| super::workspace::url_path(&url))
                .collect()
        })
        .await
    }
}

pub async fn choose_application() -> Result<Option<PathBuf>> {
    Ok(choose_files(false, &["app"]).await?.into_iter().next())
}

pub fn save_file(
    initial: Option<&Path>,
    name: &str,
) -> impl Future<Output = Result<Option<PathBuf>>> + use<> {
    #[cfg(feature = "test-support")]
    let fixture = testing::NEXT_SAVE.with(|next| next.borrow_mut().take());
    let panel = (|| -> Result<_> {
        let marker = super::main_thread()?;
        let panel = NSSavePanel::savePanel(marker);
        panel.setNameFieldStringValue(&NSString::from_str(name));
        if let Some(path) = initial {
            let url = super::workspace::file_url(path)?;
            panel.setDirectoryURL(Some(&url));
        }
        Ok(panel)
    })();
    async move {
        #[cfg(feature = "test-support")]
        if let Some(path) = fixture {
            return Ok(Some(path));
        }
        let panel = panel?;
        let selected = panel.clone();
        present(&panel, move |response| {
            if response != 1 {
                return Ok(None);
            }
            selected
                .URL()
                .map(|url| super::workspace::url_path(&url))
                .transpose()
        })
        .await
    }
}

async fn present<T: 'static>(
    panel: &NSSavePanel,
    read: impl Fn(isize) -> Result<T> + 'static,
) -> Result<T> {
    let (send, receive) = tokio::sync::oneshot::channel();
    let send = RefCell::new(Some(send));
    // runModal re-enters GPUI's dispatcher while a listener still holds AppCell.
    #[cfg(feature = "test-support")]
    testing::ACTIVE.with(|active| *active.borrow_mut() = Some(panel.retain()));
    let completion = RcBlock::new(move |response| {
        if let Some(send) = send.borrow_mut().take() {
            #[cfg(feature = "test-support")]
            testing::ACTIVE.with(|active| active.borrow_mut().take());
            let _ = send.send(read(response));
        }
    });
    if let Some(owner) = NSApplication::sharedApplication(super::main_thread()?).keyWindow() {
        panel.beginSheetModalForWindow_completionHandler(&owner, &completion);
    } else {
        panel.beginWithCompletionHandler(&completion);
    }
    receive.await.map_err(|error| {
        AppError::internal(format!("Native dialog closed without a response: {error}"))
    })?
}

#[cfg(feature = "test-support")]
pub mod testing {
    use super::*;
    use objc2::rc::Retained;
    thread_local! {
        pub(super) static ACTIVE: RefCell<Option<Retained<NSSavePanel>>> = const { RefCell::new(None) };
        pub(super) static NEXT_FILES: RefCell<Option<Vec<PathBuf>>> = const { RefCell::new(None) };
        pub(super) static NEXT_DIRECTORY: RefCell<Option<Option<PathBuf>>> = const { RefCell::new(None) };
        pub(super) static NEXT_SAVE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    }
    pub fn select_files_on_next_open(files: Vec<PathBuf>) {
        NEXT_FILES.with(|next| *next.borrow_mut() = Some(files));
    }
    pub fn choose_directory_on_next_open(directory: Option<PathBuf>) {
        NEXT_DIRECTORY.with(|next| *next.borrow_mut() = Some(directory));
    }
    pub fn save_to_on_next_open(path: PathBuf) {
        NEXT_SAVE.with(|next| *next.borrow_mut() = Some(path));
    }
    pub fn is_open() -> bool {
        ACTIVE.with(|active| active.borrow().is_some())
    }
    pub fn cancel() {
        let panel = ACTIVE
            .with(|active| active.borrow().clone())
            .expect("native panel is open");
        unsafe {
            panel.cancel(None);
        }
    }
}
