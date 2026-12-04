//! Windows 的默认主修饰键是 Control；用户显式覆盖保持原样。
pub(super) fn defaults(keys: &[&str]) -> Vec<String> {
    keys.iter()
        .map(|key| {
            key.strip_prefix("cmd-")
                .map_or_else(|| (*key).to_owned(), |suffix| format!("ctrl-{suffix}"))
        })
        .collect()
}
