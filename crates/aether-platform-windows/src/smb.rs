use aether_core::{AppError, AppErrorKind, CancelToken, Result, remote::RemoteConnection};
use std::path::PathBuf;
use windows::{
    Win32::NetworkManagement::WNet::*,
    core::{PCWSTR, PWSTR},
};
mod address;
pub fn mount(
    connection: &RemoteConnection,
    password: &str,
    cancel: &CancelToken,
) -> Result<Vec<PathBuf>> {
    cancel.check()?;
    let remote = address::unc_path(connection)?;
    // WNet 建立共享根连接，导航仍保留用户指定的子目录。
    let root = remote
        .components()
        .next()
        .ok_or_else(|| AppError::new(AppErrorKind::InvalidPath, "Invalid SMB share path"))?;
    let path = crate::wide::wide(root.as_os_str());
    let user = crate::wide::wide(&connection.username);
    let password = crate::wide::wide(password);
    let resource = NETRESOURCEW {
        dwType: RESOURCETYPE_DISK,
        lpRemoteName: PWSTR(path.as_ptr().cast_mut()),
        ..Default::default()
    };
    let code = unsafe {
        WNetAddConnection2W(
            &resource,
            if password.len() > 1 {
                PCWSTR(password.as_ptr())
            } else {
                PCWSTR::null()
            },
            if user.len() > 1 {
                PCWSTR(user.as_ptr())
            } else {
                PCWSTR::null()
            },
            CONNECT_TEMPORARY,
        )
    };
    if code.0 != 0 {
        return Err(AppError::new(
            AppErrorKind::Network,
            "Windows could not connect to the SMB share",
        )
        .with_code(format!("smb.windows.{}", code.0)));
    }
    cancel.check()?;
    Ok(vec![remote])
}
