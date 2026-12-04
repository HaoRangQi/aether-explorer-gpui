use aether_core::Result;
use std::path::{Path, PathBuf};
use windows::{
    Win32::{
        Foundation::ERROR_CANCELLED,
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree},
        UI::Shell::*,
    },
    core::{Interface, PCWSTR},
};
enum Pick {
    Directory(Option<PathBuf>),
    Files(bool, Vec<String>),
    Save(Option<PathBuf>, String),
}
fn path(item: &IShellItem) -> Result<PathBuf> {
    let value = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.map_err(crate::native_error)?;
    let path = unsafe { crate::wide::path_from_wide(value.0) };
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    Ok(path)
}
fn pick(kind: Pick) -> Result<Vec<PathBuf>> {
    unsafe {
        let dialog: IFileDialog = match &kind {
            Pick::Save(..) => {
                CoCreateInstance::<_, IFileSaveDialog>(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)
                    .and_then(|d| d.cast())
            }
            _ => {
                CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
                    .and_then(|d| d.cast())
            }
        }
        .map_err(crate::native_error)?;
        let mut options = dialog.GetOptions().map_err(crate::native_error)?
            | FOS_FORCEFILESYSTEM
            | FOS_NOCHANGEDIR;
        let initial = match &kind {
            Pick::Directory(p) => {
                options |= FOS_PICKFOLDERS;
                p.as_deref()
            }
            Pick::Save(p, name) => {
                options |= FOS_OVERWRITEPROMPT;
                dialog
                    .SetFileName(PCWSTR(crate::wide::wide(name).as_ptr()))
                    .map_err(crate::native_error)?;
                p.as_deref()
            }
            Pick::Files(multiple, _) => {
                if *multiple {
                    options |= FOS_ALLOWMULTISELECT;
                }
                options |= FOS_FILEMUSTEXIST;
                None
            }
        };
        if let Some(initial) = initial {
            let item: IShellItem =
                SHCreateItemFromParsingName(PCWSTR(crate::wide::wide(initial).as_ptr()), None)
                    .map_err(crate::native_error)?;
            dialog.SetFolder(&item).map_err(crate::native_error)?;
        }
        let extensions = match &kind {
            Pick::Files(_, ext) => ext.clone(),
            _ => Vec::new(),
        };
        let label = crate::wide::wide("Files");
        let pattern = crate::wide::wide(
            extensions
                .iter()
                .map(|e| format!("*.{e}"))
                .collect::<Vec<_>>()
                .join(";"),
        );
        if !extensions.is_empty() {
            dialog
                .SetFileTypes(&[Common::COMDLG_FILTERSPEC {
                    pszName: PCWSTR(label.as_ptr()),
                    pszSpec: PCWSTR(pattern.as_ptr()),
                }])
                .map_err(crate::native_error)?;
        }
        dialog.SetOptions(options).map_err(crate::native_error)?;
        match dialog.Show(None) {
            Ok(()) => {}
            Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => return Ok(Vec::new()),
            Err(e) => return Err(crate::native_error(e)),
        }
        if matches!(kind, Pick::Save(..)) {
            return path(&dialog.GetResult().map_err(crate::native_error)?).map(|p| vec![p]);
        }
        let items = dialog
            .cast::<IFileOpenDialog>()
            .and_then(|d| d.GetResults())
            .map_err(crate::native_error)?;
        (0..items.GetCount().map_err(crate::native_error)?)
            .map(|i| path(&items.GetItemAt(i).map_err(crate::native_error)?))
            .collect()
    }
}
pub fn choose_directory(
    initial: Option<&Path>,
) -> impl std::future::Future<Output = Result<Option<PathBuf>>> + use<> {
    let initial = initial.map(Path::to_owned);
    async move {
        Ok(
            super::shell::background(move || pick(Pick::Directory(initial)))
                .await?
                .into_iter()
                .next(),
        )
    }
}
pub fn choose_files(
    multiple: bool,
    extensions: &[&str],
) -> impl std::future::Future<Output = Result<Vec<PathBuf>>> + use<> {
    let ext = extensions.iter().map(|e| e.to_string()).collect();
    super::shell::background(move || pick(Pick::Files(multiple, ext)))
}
pub async fn choose_application() -> Result<Option<PathBuf>> {
    Ok(choose_files(false, &["exe", "com"])
        .await?
        .into_iter()
        .next())
}
pub fn save_file(
    initial: Option<&Path>,
    name: &str,
) -> impl std::future::Future<Output = Result<Option<PathBuf>>> + use<> {
    let initial = initial.map(Path::to_owned);
    let name = name.to_owned();
    async move {
        Ok(
            super::shell::background(move || pick(Pick::Save(initial, name)))
                .await?
                .into_iter()
                .next(),
        )
    }
}
