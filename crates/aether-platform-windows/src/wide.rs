use std::{
    ffi::{OsStr, OsString},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
};
pub fn wide(value: impl AsRef<OsStr>) -> Vec<u16> {
    value.as_ref().encode_wide().chain(Some(0)).collect()
}
/// # Safety
/// 指针必须指向有效、以 NUL 结尾的 Windows 字符串。
pub unsafe fn path_from_wide(value: *const u16) -> PathBuf {
    let mut len = 0;
    while unsafe { *value.add(len) } != 0 {
        len += 1;
    }
    OsString::from_wide(unsafe { std::slice::from_raw_parts(value, len) }).into()
}
