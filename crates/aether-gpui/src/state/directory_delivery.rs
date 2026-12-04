use aether_core::DirectoryEvent;

/// 单次 UI 更新接收的最大条目数。
pub const UI_SLICE_LIMIT: usize = 64;

/// 按枚举顺序拆开条目批次，保留 `Finished`、`Failed` 的内容和交付顺序。
pub fn split_event(event: DirectoryEvent) -> Vec<DirectoryEvent> {
    match event {
        DirectoryEvent::Batch { request, entries } => {
            let mut slices = Vec::with_capacity(entries.len().div_ceil(UI_SLICE_LIMIT));
            let mut entries = entries.into_iter();
            loop {
                let slice = entries.by_ref().take(UI_SLICE_LIMIT).collect::<Vec<_>>();
                if slice.is_empty() {
                    break;
                }
                slices.push(DirectoryEvent::Batch {
                    request,
                    entries: slice,
                });
            }
            slices
        }
        terminal => vec![terminal],
    }
}
