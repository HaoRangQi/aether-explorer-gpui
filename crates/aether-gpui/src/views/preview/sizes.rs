//! 文件信息面板只消费后台统计状态，不在绘制期间遍历文件系统。
use super::*;

impl Explorer {
    pub(super) fn preview_size_value(&self, fallback: Option<u64>, allocated: bool) -> String {
        if self.preview_sizes.is_loading() {
            return "—".into();
        }
        match self.preview_sizes.result() {
            Some(Ok(size)) => {
                let bytes = if allocated {
                    size.allocated_bytes
                } else {
                    size.bytes
                };
                let value = if bytes >= 1024 {
                    format!(
                        "{} ({bytes} {})",
                        format_size(Some(bytes)),
                        self.t("字节", "bytes")
                    )
                } else {
                    format_size(Some(bytes))
                };
                if size.is_approximate {
                    format!("≥ {value}")
                } else {
                    value
                }
            }
            Some(Err(_)) => "—".into(),
            None => format_size(fallback),
        }
    }

    pub(super) fn render_preview_size_status(&self) -> Option<AnyElement> {
        let status = if self.preview_sizes.is_loading() {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    crate::views::expressive::loading_mark(
                        "preview-folder-size-loader",
                        self.t("正在精确计算文件夹大小", "Calculating exact folder size"),
                    )
                    .size(24.)
                    .map(|element| crate::ui_test::probe("preview-size-mark", element)),
                )
                .child(self.t("正在精确计算…", "Calculating exact size…"))
                .map(|element| crate::ui_test::probe("preview-size-loading", element))
        } else {
            match self.preview_sizes.result()? {
                Ok(size) if size.is_approximate => div()
                    .text_color(color(ColorRole::ERROR))
                    .child(format!(
                        "{}：{} {}",
                        self.t("部分统计", "Partial total"),
                        size.skipped_count,
                        self.t("项无法读取", "unreadable items")
                    ))
                    .map(|element| crate::ui_test::probe("preview-size-partial", element)),
                Ok(_) => return None,
                Err(error) => div()
                    .text_color(color(ColorRole::ERROR))
                    .child(format!(
                        "{}：{error}",
                        self.t("无法计算大小", "Could not calculate size")
                    ))
                    .map(|element| crate::ui_test::probe("preview-size-failed", element)),
            }
        };
        Some(
            div()
                .text_size(theme::text_size(12.))
                .line_height(theme::text_size(17.))
                .text_color(self.inspector_tokens().secondary)
                .child(status)
                .into_any_element(),
        )
    }

    pub(super) fn render_preview_size_contents(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let size = self.preview_sizes.result()?.as_ref().ok()?;
        Some(self.preview_detail(
            "contents",
            self.t("包含", "Contains"),
            format!(
                "{} {} · {} {}",
                size.file_count,
                self.t("个文件", "files"),
                size.directory_count,
                self.t("个子文件夹", "subfolders")
            ),
            cx,
        ))
    }
}
