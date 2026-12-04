//! macOS NetFS 负责 SMB 认证、钥匙串和共享选择；返回挂载点供应用内浏览。
use aether_core::{AppError, AppErrorKind, CancelToken, Result, remote::RemoteConnection};
use block2::{Block, RcBlock};
use objc2::rc::Retained;
use objc2_foundation::{NSArray, NSString, NSURL};
use std::{ffi::c_void, path::PathBuf, sync::mpsc, time::Duration};

type MountReport = Block<dyn Fn(i32, *mut c_void, *const NSArray<NSString>)>;
#[link(name = "NetFS", kind = "framework")]
unsafe extern "C" {
    fn NetFSMountURLAsync(
        url: *const NSURL,
        mountpath: *const NSURL,
        user: *const NSString,
        password: *const NSString,
        open_options: *const c_void,
        mount_options: *const c_void,
        request: *mut *mut c_void,
        queue: *mut c_void,
        report: &MountReport,
    ) -> i32;
    fn NetFSMountURLCancel(request: *mut c_void) -> i32;
}
unsafe extern "C" {
    fn dispatch_get_global_queue(identifier: isize, flags: usize) -> *mut c_void;
}

pub fn mount(
    connection: &RemoteConnection,
    password: &str,
    cancel: &CancelToken,
) -> Result<Vec<PathBuf>> {
    cancel.check()?;
    let address = connection.smb_url()?;
    #[cfg(feature = "test-support")]
    if let Some(result) = testing::capture(&address) {
        return result;
    }
    let url = NSURL::URLWithString(&NSString::from_str(&address)).ok_or_else(|| {
        AppError::new(AppErrorKind::InvalidPath, "Invalid SMB URL").with_code("smb.invalid_address")
    })?;
    let user = (!connection.username.is_empty()).then(|| NSString::from_str(&connection.username));
    let password = (!password.is_empty()).then(|| NSString::from_str(password));
    let pointer = |value: &Option<Retained<NSString>>| {
        value
            .as_deref()
            .map_or(std::ptr::null(), |value| value as *const _)
    };
    let (send, receive) = mpsc::channel();
    let report = RcBlock::new(
        move |status: i32, _: *mut c_void, points: *const NSArray<NSString>| {
            let result = if status != 0 {
                Err(mount_error(status))
            } else if points.is_null() {
                Err(mount_error(-5998))
            } else {
                let paths = unsafe { &*points }
                    .iter()
                    .map(|point| PathBuf::from(point.to_string()))
                    .collect::<Vec<_>>();
                if paths.is_empty() {
                    Err(mount_error(-5998))
                } else {
                    Ok(paths)
                }
            };
            let _ = send.send(result);
        },
    );
    let mut request = std::ptr::null_mut();
    let status = unsafe {
        NetFSMountURLAsync(
            &*url,
            std::ptr::null(),
            pointer(&user),
            pointer(&password),
            std::ptr::null(),
            std::ptr::null(),
            &mut request,
            dispatch_get_global_queue(0, 0),
            &report,
        )
    };
    if status != 0 {
        return Err(mount_error(status));
    }
    loop {
        match receive.recv_timeout(Duration::from_millis(100)) {
            Ok(result) => return result,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(mount_error(-6600)),
            Err(mpsc::RecvTimeoutError::Timeout) if cancel.is_cancelled() => {
                if !request.is_null() {
                    unsafe {
                        NetFSMountURLCancel(request);
                    }
                }
                return cancel.check().and_then(|_| Err(mount_error(-128)));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

fn mount_error(status: i32) -> AppError {
    let (kind, code) = match status {
        -128 => (AppErrorKind::Cancelled, "smb.cancelled"),
        -5998 | -6003 => (AppErrorKind::NotFound, "smb.no_shares"),
        -5996 | -5997 => (AppErrorKind::Unsupported, "smb.protocol"),
        -5045 | -5046 | -5999 | -6004 | 13 => (AppErrorKind::Authentication, "smb.authentication"),
        _ => (AppErrorKind::Network, "smb.connection"),
    };
    AppError::new(kind, format!("NetFS mount failed ({status})")).with_code(code)
}

#[cfg(feature = "test-support")]
pub mod testing {
    use super::*;
    use std::sync::Mutex;
    static FIXTURE: Mutex<Option<(Vec<PathBuf>, Vec<String>)>> = Mutex::new(None);
    pub fn start(paths: Vec<PathBuf>) {
        *FIXTURE.lock().unwrap() = Some((paths, Vec::new()));
    }
    pub fn finish() -> Vec<String> {
        FIXTURE
            .lock()
            .unwrap()
            .take()
            .map(|(_, calls)| calls)
            .unwrap_or_default()
    }
    pub(super) fn capture(address: &str) -> Option<Result<Vec<PathBuf>>> {
        let mut fixture = FIXTURE.lock().unwrap();
        let (paths, calls) = fixture.as_mut()?;
        calls.push(address.to_owned());
        Some(Ok(paths.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_and_native_failures_remain_distinct() {
        assert_eq!(mount_error(-128).kind, AppErrorKind::Cancelled);
        assert_eq!(mount_error(-5998).code, "smb.no_shares");
        assert_eq!(mount_error(13).kind, AppErrorKind::Authentication);
        let cancel = CancelToken::new();
        cancel.cancel();
        let connection =
            RemoteConnection::from_smb_address("", "smb://fixture.invalid/share").unwrap();
        assert_eq!(
            mount(&connection, "", &cancel).unwrap_err().kind,
            AppErrorKind::Cancelled
        );
    }
}
