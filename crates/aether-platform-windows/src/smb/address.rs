//! 将共享连接转换为 Windows UNC；不在这里建立网络连接。
use aether_core::{AppError, AppErrorKind, Result, remote::RemoteConnection};
use std::path::PathBuf;

pub(crate) fn unc_path(connection: &RemoteConnection) -> Result<PathBuf> {
    connection.smb_url()?;
    if connection.port != 445 {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            "Windows system SMB connections require port 445",
        )
        .with_code("smb.unsupported_port"));
    }
    let path = aether_core::remote::normalize_path(&connection.base_path)?;
    if path.trim_matches('/').is_empty() {
        return Err(
            AppError::new(AppErrorKind::InvalidPath, "Specify the SMB share name")
                .with_code("smb.invalid_address"),
        );
    }
    for component in path.split('/').filter(|part| !part.is_empty()) {
        aether_core::validate_child_name(std::ffi::OsStr::new(component))?;
        if component.contains('\\') {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Invalid Windows SMB path component",
            ));
        }
    }
    let host = if connection.host.parse::<std::net::Ipv6Addr>().is_ok() {
        format!("{}.ipv6-literal.net", connection.host.replace(':', "-"))
    } else {
        connection.host.clone()
    };
    // core 已解码 base_path，不能再次把 URL 中的百分号编码作为文件名。
    Ok(format!("\\\\{host}{}", path.replace('/', "\\")).into())
}
