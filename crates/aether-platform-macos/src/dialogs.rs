use aether_core::Result;
use objc2_app_kit::{NSOpenPanel, NSSavePanel};
use objc2_foundation::{NSArray, NSString};
use std::path::{Path, PathBuf};

pub fn choose_directory(initial: Option<&Path>) -> Result<Option<PathBuf>> {
    let marker = super::main_thread()?;
    let panel = NSOpenPanel::openPanel(marker);
    panel.setCanChooseDirectories(true);
    panel.setCanChooseFiles(false);
    panel.setAllowsMultipleSelection(false);
    if let Some(path) = initial {
        let url = super::workspace::file_url(path)?;
        panel.setDirectoryURL(Some(&url));
    }
    if panel.runModal() != 1 {
        return Ok(None);
    }
    panel
        .URL()
        .map(|url| super::workspace::url_path(&url))
        .transpose()
}

pub fn choose_files(multiple: bool, extensions: &[&str]) -> Result<Vec<PathBuf>> {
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
    if panel.runModal() != 1 {
        return Ok(Vec::new());
    }
    panel
        .URLs()
        .iter()
        .map(|url| super::workspace::url_path(&url))
        .collect()
}

pub fn choose_application() -> Result<Option<PathBuf>> {
    Ok(choose_files(false, &["app"])?.into_iter().next())
}

pub fn save_file(initial: Option<&Path>, name: &str) -> Result<Option<PathBuf>> {
    let marker = super::main_thread()?;
    let panel = NSSavePanel::savePanel(marker);
    panel.setNameFieldStringValue(&NSString::from_str(name));
    if let Some(path) = initial {
        let url = super::workspace::file_url(path)?;
        panel.setDirectoryURL(Some(&url));
    }
    if panel.runModal() != 1 {
        return Ok(None);
    }
    panel
        .URL()
        .map(|url| super::workspace::url_path(&url))
        .transpose()
}
