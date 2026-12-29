//! 只显示来源已经声明的元数据，不探测本地文件、打开方式或媒体内容。
use super::*;

impl Explorer {
    pub(super) fn snapshot_details(&self, entry: &FileEntry, cx: &mut Context<Self>) -> AnyElement {
        let Location::Snapshot(item) = &entry.key.0 else {
            unreachable!()
        };
        let kind = if entry.is_symlink {
            self.t("符号链接（不跟随）", "Link (not followed)")
        } else {
            kind_label(entry)
        };
        let bytes = |n: u64| {
            if n < 1024 {
                format_size(Some(n))
            } else {
                format!(
                    "{}  ·  {n} {}",
                    format_size(Some(n)),
                    self.t("字节", "bytes")
                )
            }
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .pt_3()
            .child(
                div()
                    .flex()
                    .justify_center()
                    .py_3()
                    .child(self.file_icon_element(entry, 76.)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_color(color(ColorRole::PRIMARY))
                    .text_size(theme::text_size(13.))
                    .child(icon("lock").size(px(16.)))
                    .child(self.t("只读快照", "Read-only snapshot")),
            )
            .child(self.preview_detail(
                "source",
                self.t("来源", "Source"),
                item.root().name().into(),
                cx,
            ))
            .child(self.preview_detail("kind", self.t("类型", "Kind"), kind, cx))
            .when_some(item.row(), |d, row| {
                d.child(self.preview_detail(
                    "row",
                    self.t("原表行号", "Row"),
                    (row + 1).to_string(),
                    cx,
                ))
            })
            .when(entry.is_dir, |d| {
                d.child(self.preview_detail(
                    "contents",
                    self.t("直接子项", "Children"),
                    item.children().len().to_string(),
                    cx,
                ))
            })
            .child(self.preview_detail("size", self.t("大小", "Size"), bytes(item.size()), cx))
            .when_some(item.packed_size(), |d, packed| {
                d.child(self.preview_detail(
                    "packed",
                    self.t("压缩后", "Packed"),
                    bytes(packed),
                    cx,
                ))
                .when(item.size() > 0 && packed < item.size(), |d| {
                    let saved = (item.size() - packed) as f64 / item.size() as f64;
                    d.child(
                        div()
                            .relative()
                            .w_full()
                            .rounded_full()
                            .h(px(6.))
                            .overflow_hidden()
                            .bg(color(ColorRole::ON_SURFACE).opacity(0.14))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .w(relative(saved as f32))
                                    .bg(color(ColorRole::PRIMARY)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(theme::text_size(12.))
                            .text_color(self.inspector_tokens().secondary)
                            .child(format!(
                                "{} {:.1}%",
                                self.t("节省空间", "Space saved"),
                                saved * 100.
                            )),
                    )
                })
            })
            .child(self.preview_detail(
                "path",
                self.t("内部路径", "Path"),
                item.relative_path(),
                cx,
            ))
            .map(|v| crate::ui_test::probe("source-details", v))
            .into_any_element()
    }
}
