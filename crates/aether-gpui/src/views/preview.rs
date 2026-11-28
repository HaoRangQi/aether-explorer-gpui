use crate::{
    app::{Dialog, Explorer},
    state::projection::{format_date, format_size, kind_label},
    theme,
    views::{
        file_actions::FileAction,
        icon,
        scrollbars::{self, SCROLL_AREA},
    },
};
use aether_core::{FileEntry, Location};
use gpui_kit::{base::Scrollbar, prelude::*, *};
use gpui_kit_material::prelude::*;

mod actions;

impl Explorer {
    pub fn render_preview(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.selected();
        let scroll = self.assets.preview_scroll.clone();
        if self.assets.preview_scroll_generation != self.preview_generation {
            scroll.set_offset(point(px(0.), px(0.)));
            self.assets.preview_scroll_generation = self.preview_generation;
        }
        let content = match selected.as_slice() {
            [] => div()
                .py_12()
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .text_color(theme::tokens().secondary)
                .child(icon("touch_app").size(px(40.)))
                .child(self.t("选择文件以查看详情", "Select a file to see its details"))
                .into_any_element(),
            [entry] => self.render_single_preview(entry, cx),
            entries => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(
                            "{} {}",
                            entries.len(),
                            self.t("项已选择", "items selected")
                        )),
                )
                .child(preview_detail(
                    self.t("总大小", "Total size"),
                    format_size(Some(entries.iter().filter_map(|e| e.size_bytes).sum())),
                ))
                .child(self.render_preview_actions(entries, cx))
                .into_any_element(),
        };
        div()
            .id("preview-panel")
            .w(px(336.))
            .min_h_0()
            .flex_shrink_0()
            .border_l_1()
            .border_color(theme::tokens().divider)
            .bg(theme::tokens().panel)
            .flex()
            .flex_col()
            .child(
                div()
                    .px_4()
                    .py_2()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.t("文件信息", "File info")),
                    )
                    .child(
                        IconButton::new(
                            "close-preview",
                            icon("close"),
                            self.t("关闭预览", "Close preview"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_preview = false;
                            this.preview_attachment = None;
                            this.native_preview = None;
                            this.preview_generation += 1;
                            cx.notify();
                        })),
                    ),
            )
            .child(
                div()
                    .relative()
                    .group(SCROLL_AREA)
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("preview-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .child(div().p_4().pt_1().flex().flex_col().gap_4().child(content)),
                    )
                    .child(scrollbars::on_hover(
                        Scrollbar::vertical(&scroll).id("preview-scrollbar"),
                    )),
            )
            .into_any_element()
    }

    fn render_single_preview(&mut self, entry: &FileEntry, cx: &mut Context<Self>) -> AnyElement {
        let extension = entry
            .path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let image = matches!(
            extension.as_str(),
            "png"
                | "jpg"
                | "jpeg"
                | "gif"
                | "webp"
                | "heic"
                | "avif"
                | "tif"
                | "tiff"
                | "bmp"
                | "svg"
        );
        let hero = if image {
            // A bounded 512-pixel thumbnail fills a real, non-shrinking preview area.
            self.preview_hero(248.)
                .child(self.thumbnail_element(entry, 248., cx))
                .into_any_element()
        } else if let Some(attachment) = self
            .preview_attachment
            .clone()
            .filter(|_| self.dialog.is_none())
        {
            self.preview_hero(248.).child(attachment).into_any_element()
        } else if let Some(text) = self.preview_text.clone() {
            self.preview_hero(248.)
                .child(
                    div()
                        .size_full()
                        .p_3()
                        .overflow_hidden()
                        .font_family("Menlo")
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .line_clamp(14)
                        .child(text),
                )
                .into_any_element()
        } else {
            self.preview_hero(112.)
                .child(self.file_icon_element(entry, 72.))
                .into_any_element()
        };
        let local_file = !entry.is_dir && matches!(entry.key.0, Location::Local(_));
        let app_name = local_file.then(|| self.preview_application_name(entry));
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(hero)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(18.))
                            .line_height(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(entry.display_name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme::tokens().secondary)
                            .child(kind_label(entry)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::tokens().secondary)
                            .child(self.t("详情", "Details")),
                    )
                    .children(
                        [
                            (self.t("大小", "Size"), format_size(entry.size_bytes)),
                            (
                                self.t("占用空间", "On disk"),
                                format_size(entry.allocated_bytes),
                            ),
                            (self.t("修改时间", "Modified"), format_date(entry.modified)),
                            (self.t("创建时间", "Created"), format_date(entry.created)),
                            (self.t("添加时间", "Added"), format_date(entry.added)),
                            (
                                self.t("上次打开", "Last opened"),
                                format_date(entry.last_opened),
                            ),
                            (
                                self.t("位置", "Where"),
                                entry
                                    .path
                                    .parent()
                                    .map(|p| p.display().to_string())
                                    .unwrap_or_default(),
                            ),
                        ]
                        .into_iter()
                        .map(|(label, value)| preview_detail(label, value)),
                    )
                    .when_some(app_name, |d, name| {
                        d.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .w(px(74.))
                                        .flex_shrink_0()
                                        .text_size(px(12.))
                                        .text_color(theme::tokens().secondary)
                                        .child(self.t("打开方式", "Open with")),
                                )
                                .child(
                                    MaterialButton::new("inspector-open-with")
                                        .variant(ButtonVariant::Outlined)
                                        .accessibility_label(format!(
                                            "{}: {name}",
                                            self.t("打开方式", "Open with")
                                        ))
                                        .flex_1()
                                        .min_w_0()
                                        .icon(icon("expand_more"))
                                        .child(name)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.run_file_action(FileAction::OpenWith, window, cx)
                                        })),
                                ),
                        )
                    }),
            )
            .child(self.render_preview_actions(std::slice::from_ref(entry), cx))
            .into_any_element()
    }

    fn preview_hero(&self, height: f32) -> Div {
        div()
            .h(px(height))
            .min_h(px(height))
            .w_full()
            .flex_shrink_0()
            .rounded(px(18.))
            .overflow_hidden()
            .bg(color(ColorRole::SURFACE_CONTAINER))
            .flex()
            .items_center()
            .justify_center()
    }

    fn preview_application_name(&mut self, entry: &FileEntry) -> String {
        let stale = self
            .assets
            .preview_application
            .as_ref()
            .is_none_or(|(key, generation, _)| {
                key != &entry.key || *generation != self.preview_generation
            });
        if stale || self.dialog == Some(Dialog::OpenWith) {
            let name = if self.dialog == Some(Dialog::OpenWith) {
                self.open_with_applications
                    .iter()
                    .find(|app| app.is_default)
                    .map(|app| app.name.clone())
            } else {
                aether_platform_macos::workspace::open_with_options(&entry.path)
                    .ok()
                    .and_then(|apps| {
                        apps.into_iter()
                            .find(|app| app.is_default)
                            .map(|app| app.name)
                    })
            }
            .unwrap_or_else(|| self.t("选择应用…", "Choose app…"));
            self.assets.preview_application =
                Some((entry.key.clone(), self.preview_generation, name));
        }
        self.assets.preview_application.as_ref().unwrap().2.clone()
    }
}

fn preview_detail(label: String, value: String) -> Div {
    div()
        .flex()
        .gap_2()
        .text_size(px(12.))
        .line_height(px(17.))
        .child(
            div()
                .w(px(74.))
                .flex_shrink_0()
                .text_color(theme::tokens().secondary)
                .child(label),
        )
        .child(div().flex_1().min_w_0().line_clamp(3).child(value))
}
