use super::*;
use aether_core::CancelToken;
use std::path::Path;

#[derive(Default)]
pub(super) struct ShortcutCounts {
    values: std::collections::HashMap<usize, Count>,
    cancel: CancelToken,
}

impl Drop for ShortcutCounts {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

#[derive(Debug, PartialEq)]
enum Count {
    Reading,
    Items(usize),
    Limited,
    Unavailable,
}

// 仅在用户点击时枚举当前层，不打开文件，也不递归进入子目录。
fn count(path: &Path, hidden: bool, cancel: &CancelToken, budget: usize) -> std::io::Result<Count> {
    let mut items = 0;
    for (index, entry) in std::fs::read_dir(path)?.enumerate() {
        if cancel.is_cancelled() {
            return Ok(Count::Unavailable);
        }
        if index >= budget {
            return Ok(Count::Limited);
        }
        let name = entry?.file_name();
        if hidden || !name.as_encoded_bytes().starts_with(b".") {
            items += 1;
        }
    }
    Ok(Count::Items(items))
}

impl Explorer {
    fn count_shortcut(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(item) = self.home.shortcuts.rows.get(index) else {
            return;
        };
        if matches!(self.home.counts.values.get(&index), Some(Count::Reading)) {
            return;
        }
        let path = item.path.clone();
        let hidden = self.settings.bool("showHiddenFiles");
        let cancel = self.home.counts.cancel.clone();
        let owner = cancel.clone();
        self.home.counts.values.insert(index, Count::Reading);
        self.job(
            move || Ok(count(&path, hidden, &cancel, 10_000)?),
            move |this, result, _| {
                if !owner.is_cancelled() {
                    this.home
                        .counts
                        .values
                        .insert(index, result.unwrap_or(Count::Unavailable));
                }
            },
            cx,
        );
        cx.notify();
    }

    pub(super) fn shortcut_count_button(&self, index: usize, cx: &mut Context<Self>) -> AnyElement {
        let state = self.home.counts.values.get(&index);
        let text = match state {
            None => self.t("统计项目", "Count items"),
            Some(Count::Reading) => self.t("统计中…", "Counting…"),
            Some(Count::Limited) => self.t("超过统计上限", "Count limit reached"),
            Some(Count::Unavailable) => self.t("无法读取，重试", "Unavailable · Retry"),
            Some(Count::Items(n)) => self
                .t("{count} 项", "{count} items")
                .replace("{count}", &n.to_string()),
        };
        let label = format!("{} · {}", self.home.shortcuts.row_name(index), text);
        crate::ui_test::probe(
            ("home-count", index),
            MaterialButton::new(("home-count", index))
                .button_size(ButtonSize::Small)
                .variant(ButtonVariant::Text)
                .min_w_0()
                .disabled(matches!(state, Some(Count::Reading)))
                .accessibility_label(label)
                .icon(icon(if state.is_none() {
                    "calculate"
                } else {
                    "refresh"
                }))
                .child(div().min_w_0().truncate().child(text))
                .on_click(cx.listener(move |this, _, _, cx| this.count_shortcut(index, cx))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{CancelToken, Count, count};
    #[test]
    fn counts_one_level_with_hidden_budget_and_cancellation() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let token = CancelToken::new();
        assert_eq!(count(root, false, &token, 2).unwrap(), Count::Items(0));
        std::fs::create_dir(root.join("sub")).unwrap();
        std::fs::write(root.join("sub/nested"), b"").unwrap();
        std::fs::write(root.join(".hidden"), b"").unwrap();
        assert_eq!(count(root, false, &token, 2).unwrap(), Count::Items(1));
        assert_eq!(count(root, true, &token, 2).unwrap(), Count::Items(2));
        assert_eq!(count(root, false, &token, 1).unwrap(), Count::Limited);
        assert!(count(&root.join("missing"), false, &token, 2).is_err());
        token.cancel();
        assert_eq!(count(root, true, &token, 2).unwrap(), Count::Unavailable);
    }
}
