//! Windows Share UI 接收冻结的文件选择；系统负责目标列表和后续传输。
use aether_core::{AppError, AppErrorKind, ObjectIdentity, Result};
use std::{ffi::c_void, path::PathBuf, sync::Mutex};
use windows::{
    ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager},
    Foundation::TypedEventHandler,
    Storage::{IStorageItem, StorageFile, StorageFolder},
    Win32::{Foundation::HWND, UI::Shell::IDataTransferManagerInterop},
    core::{HSTRING, Interface},
};
pub struct Selection(Vec<(PathBuf, ObjectIdentity)>);
impl Selection {
    pub fn prepare(files: Vec<(PathBuf, ObjectIdentity)>) -> Result<Self> {
        if files.is_empty() {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "No files selected",
            ));
        }
        let selection = Self(files);
        selection.check()?;
        Ok(selection)
    }
    fn check(&self) -> Result<()> {
        for (path, identity) in &self.0 {
            if !path.is_absolute() || !ObjectIdentity::read(path)?.same_object(identity) {
                return Err(AppError::new(
                    AppErrorKind::SourceChanged,
                    "A selected file changed. Select the files again.",
                ));
            }
        }
        Ok(())
    }
}
/// # Safety
/// view 必须是所属调用线程的有效 HWND，future 完成前不能销毁窗口。
pub unsafe fn popup_for_view(
    view: *mut c_void,
    selection: Selection,
    _point: (f64, f64),
) -> impl std::future::Future<Output = Result<()>> + use<> {
    let window = view as usize;
    async move {
        let (selection, items) = super::shell::background(move || {
            selection.check()?;
            let items = selection
                .0
                .iter()
                .map(|(path, _)| {
                    let path_string = HSTRING::from(path.as_os_str());
                    let item: IStorageItem = if path.is_dir() {
                        StorageFolder::GetFolderFromPathAsync(&path_string)
                            .and_then(|op| op.join())
                            .and_then(|item| item.cast())
                    } else {
                        StorageFile::GetFileFromPathAsync(&path_string)
                            .and_then(|op| op.join())
                            .and_then(|item| item.cast())
                    }
                    .map_err(crate::native_error)?;
                    windows::core::AgileReference::new(&item).map_err(crate::native_error)
                })
                .collect::<Result<Vec<_>>>()?;
            selection.check()?;
            Ok((selection, items))
        })
        .await?;
        let interop = windows::core::factory::<DataTransferManager, IDataTransferManagerInterop>()
            .map_err(crate::native_error)?;
        let manager: DataTransferManager =
            unsafe { interop.GetForWindow(HWND(window as _)) }.map_err(crate::native_error)?;
        let (send, receive) = tokio::sync::oneshot::channel();
        let send = Mutex::new(Some(send));
        let token = manager
            .DataRequested(&TypedEventHandler::<
                DataTransferManager,
                DataRequestedEventArgs,
            >::new(move |_, args| {
                let result = (|| -> Result<()> {
                    selection.check()?;
                    let items: windows_collections::IIterable<IStorageItem> = items
                        .iter()
                        .map(|item| item.resolve().map(Some))
                        .collect::<windows::core::Result<Vec<_>>>()
                        .map_err(crate::native_error)?
                        .into();
                    let request = args
                        .as_ref()
                        .ok_or_else(|| AppError::internal("Missing share request"))?
                        .Request()
                        .map_err(crate::native_error)?;
                    let data = request.Data().map_err(crate::native_error)?;
                    data.Properties()
                        .and_then(|properties| {
                            properties.SetTitle(&HSTRING::from("Aether Explorer"))
                        })
                        .map_err(crate::native_error)?;
                    data.SetStorageItems(&items, true)
                        .map_err(crate::native_error)
                })();
                if let Ok(mut send) = send.lock()
                    && let Some(send) = send.take()
                {
                    let _ = send.send(result);
                }
                Ok(())
            }))
            .map_err(crate::native_error)?;
        struct Registration(DataTransferManager, i64);
        impl Drop for Registration {
            fn drop(&mut self) {
                let _ = self.0.RemoveDataRequested(self.1);
            }
        }
        let _registration = Registration(manager, token);
        unsafe { interop.ShowShareUIForWindow(HWND(window as _)) }.map_err(crate::native_error)?;
        // 返回表示文件已交给系统分享请求，不表示目标应用已传输完成。
        receive
            .await
            .map_err(|_| AppError::internal("Windows share request closed"))?
    }
}
