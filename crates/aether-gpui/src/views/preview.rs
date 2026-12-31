use crate::{
    app::{Dialog, Explorer},
    state::projection::{format_date, format_size, kind_label},
    theme,
    views::{file_actions::FileAction, icon, scrollbars},
};
use aether_core::{FileEntry, Location};
use gpui_kit::{base::Scrollbar, prelude::*, *};
use gpui_kit_material::prelude::*;

mod actions;
mod details;
pub(crate) use details::PreviewDetails;
mod sizes;
mod snapshot;
mod syntax;

const PANEL_WIDTH: f32 = 336.;
const CONTENT_WIDTH: f32 = PANEL_WIDTH - 1. - 24.;

impl Explorer {
    pub(super) fn preview_panel_width(&self) -> f32 {
        if self.sidebar_shell() || self.shell() == aether_core::skin_plugins::Shell::Transfer {
            280.
        } else {
            PANEL_WIDTH
        }
    }

    pub(super) fn set_preview_visible(
        &mut self,
        visible: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show_preview = visible;
        if !visible {
            self.preview_details = None;
        }
        self.load_preview(window, cx);
        cx.notify();
    }

    pub(super) fn render_preview(
        &mut self,
        parent_row: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let entrance = super::motion::Entrance::sample(
            "preview-entrance",
            self.assets.reduced_motion,
            window,
            cx,
        );
        let pane = self.tab().pane();
        let selected = pane.selection_info();
        let single = pane.single_selected().cloned();
        self.sync_preview_sizes(cx);
        self.sync_preview_details(single.as_ref(), cx);
        let scroll = self.assets.preview_scroll.clone();
        let previous_viewport_height = scroll.bounds().size.height;
        let owner = cx.entity_id();
        if self.assets.preview_scroll_generation != self.preview_generation {
            scroll.set_offset(point(px(0.), px(0.)));
            self.assets.preview_scroll_generation = self.preview_generation;
        }
        let content = match single.as_ref() {
            None if selected.indices.is_empty() => div()
                .py_12()
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .text_color(self.inspector_tokens().secondary)
                .child(icon("touch_app").size(px(40.)))
                .child(self.t("选择文件以查看详情", "Select a file to see its details"))
                .into_any_element(),
            Some(entry) if matches!(entry.key.0, Location::Snapshot(_)) => {
                self.snapshot_details(entry, cx)
            }
            Some(entry) => div()
                .flex()
                .flex_col()
                .child(self.render_plugin_preview_choices(entry, cx))
                .child(self.render_single_preview(entry, window, cx))
                .into_any_element(),
            None => div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .text_size(theme::text_size(20.))
                        .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                        .child(format!(
                            "{} {}",
                            selected.indices.len(),
                            self.t("项已选择", "items selected")
                        )),
                )
                .children(self.render_preview_size_status())
                .child(self.preview_detail(
                    "total-size",
                    self.t("总大小", "Total size"),
                    self.preview_size_value(selected.total_bytes, false),
                    cx,
                ))
                .child(self.preview_detail(
                    "allocated",
                    self.t("占用空间", "On disk"),
                    self.preview_size_value(selected.allocated_bytes, true),
                    cx,
                ))
                .children(self.render_preview_size_contents(cx))
                .child(self.render_preview_actions(cx))
                .into_any_element(),
        };
        div()
            .id("preview-panel")
            .w(px(self.preview_panel_width()))
            .relative()
            .left(entrance.offset(14.))
            .opacity(entrance.opacity())
            .min_h_0()
            // 横排固定栏宽；竖排只占剩余高度，让长详情在栏内滚动。
            .when(parent_row, |d| d.flex_shrink_0())
            .when(!parent_row, |d| d.flex_1())
            .when(self.geometry().preview_inset == 0, |d| {
                d.border_l_1().border_color(self.inspector_tokens().divider)
            })
            .when(self.geometry().preview_inset > 0, |d| {
                d.m(px(self.geometry().preview_inset.into()))
                    .rounded(px(self.geometry().preview_radius.into()))
                    .overflow_hidden()
            })
            .text_color(self.inspector_tokens().text)
            .bg(self.inspector_colors().map_or_else(
                || {
                    if self.panel_background().a < 1.0 {
                        rgba(0)
                    } else {
                        self.panel_background()
                    }
                },
                |colors| colors.background,
            ))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_4()
                    .py(px(4.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(match single.as_ref() {
                        Some(entry) => div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(theme::text_size(17.))
                                    .line_height(theme::text_size(23.))
                                    .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                                    .child(entry.display_name.clone()),
                            )
                            .child(self.preview_copy_button(
                                "name",
                                self.t("名称", "Name"),
                                Some(entry.display_name.clone()),
                                cx,
                            ))
                            .map(|element| crate::ui_test::probe("preview-name", element)),
                        _ => div()
                            .text_size(theme::text_size(15.))
                            .font_weight(theme::font_weight(FontWeight::SEMIBOLD))
                            .child(self.t("文件信息", "File info"))
                            .into_any_element(),
                    })
                    .child(
                        IconButton::new(
                            "close-preview",
                            icon("close"),
                            self.t("关闭预览", "Close preview"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.set_preview_visible(false, window, cx);
                            this.focus.focus(window, cx);
                        }))
                        .map(|element| crate::ui_test::probe("close-preview", element)),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("preview-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .child(
                                div()
                                    .p(px(12.))
                                    .pt(px(4.))
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .child(content),
                            )
                            .map(|element| crate::ui_test::probe("preview-scroll", element)),
                    )
                    .child(
                        canvas(
                            move |bounds, _, cx| {
                                if (bounds.size.height - previous_viewport_height).abs() > px(0.5) {
                                    cx.notify(owner);
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .size_full(),
                    )
                    .child(scrollbars::always(
                        Scrollbar::vertical(&scroll).id("preview-scrollbar"),
                        "preview-scroll-area",
                    )),
            )
            .map(|element| crate::ui_test::probe("preview-panel", element))
            .into_any_element()
    }

    fn render_single_preview(
        &mut self,
        entry: &FileEntry,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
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
        let measured_height = f32::from(self.assets.preview_scroll.bounds().size.height);
        let viewport_height = if measured_height > 0. {
            measured_height
        } else {
            f32::from(window.viewport_size().height) * 0.5
        };
        let hero = if image {
            let content_width = if self.sidebar_shell() {
                255.
            } else {
                CONTENT_WIDTH
            };
            // 以固定文件名标题之后的真实可用高度为准，为可滚动详情留白。
            let maximum_height = (viewport_height - f32::from(theme::text_size(120.)))
                .max(f32::from(theme::text_size(64.)))
                .min((viewport_height - 4.).max(0.))
                .min(420.);
            let image_height = self
                .cached_thumbnail_dimensions(entry, content_width)
                .map(|(width, height)| content_width * height as f32 / width.max(1) as f32)
                .unwrap_or(208.);
            let can_open = entry.capabilities.preview
                && matches!(entry.key.0, Location::Local(_))
                && self.settings.bool("enableSpacePreview");
            // 图片按宽等比绘制；长图从顶部裁切，由完整预览查看其余内容。
            self.preview_hero(image_height.min(maximum_height))
                .id("preview-open-image")
                .relative()
                .items_start()
                .child(self.thumbnail_element_sized(
                    entry,
                    content_width,
                    image_height,
                    ObjectFit::Cover,
                    cx,
                ))
                .when(can_open, |element| {
                    // 矮窗口配大字号时只保留全屏图标，避免按钮遮住大半张缩略图。
                    let label = self.t("打开完整预览", "Open full preview");
                    let action: MaterialButton =
                        if image_height.min(maximum_height) < f32::from(theme::text_size(76.)) {
                            IconButton::new("preview-full-image", icon("open_in_full"), label)
                                .variant(IconButtonVariant::Tonal)
                                .button_size(ButtonSize::ExtraSmall)
                                .into()
                        } else {
                            MaterialButton::new("preview-full-image")
                                .variant(ButtonVariant::Tonal)
                                .button_size(ButtonSize::ExtraSmall)
                                .icon(icon("open_in_full"))
                                .accessibility_label(label)
                                .child(self.t("完整预览", "Full preview"))
                        };
                    element
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.quick_look(cx)))
                        .child(
                            div().absolute().right(px(8.)).bottom(px(8.)).child(
                                action
                                    .overflow_hidden()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.quick_look(cx);
                                    }))
                                    .map(|element| {
                                        crate::ui_test::probe("preview-full-image", element)
                                    }),
                            ),
                        )
                })
                .map(|element| crate::ui_test::probe("preview-open-image", element))
                .map(|element| crate::ui_test::probe("preview-image", element))
                .into_any_element()
        } else if let Some(attachment) = self
            .preview_attachment
            .clone()
            .filter(|_| self.dialog.is_none())
        {
            // 原生播放器会接管其区域内的滚轮，矮窗口也要在首屏留出尺寸和时长。
            let height = if extension == "pdf" {
                248.
            } else {
                (viewport_height - f32::from(theme::text_size(144.))).clamp(76., 248.)
            };
            self.preview_hero(height)
                .child(attachment)
                .into_any_element()
        } else if let Some(text) = self.preview_text.clone() {
            self.preview_hero(248.)
                .child(crate::ui_test::probe(
                    "preview-text",
                    div()
                        .size_full()
                        .p_3()
                        .overflow_hidden()
                        .font_family("Menlo")
                        .text_size(theme::text_size(13.))
                        .line_height(theme::text_size(18.))
                        .line_clamp(12)
                        .child(syntax::highlight(
                            text,
                            &extension,
                            self.preview_background(),
                        )),
                ))
                .into_any_element()
        } else {
            self.preview_hero(72.)
                .child(self.file_icon_element(entry, 44.))
                .into_any_element()
        };
        let local_file = !entry.is_dir && matches!(entry.key.0, Location::Local(_));
        let app_name = local_file.then(|| self.preview_application_name(entry));
        let metadata = div()
            .flex()
            .flex_col()
            .gap_1()
            .border_t_1()
            .border_color(self.inspector_tokens().divider)
            .pt_2()
            .children(self.render_preview_size_status())
            .children(self.preview_metadata_rows(cx))
            .children(
                [
                    (
                        "size",
                        self.t("大小", "Size"),
                        self.preview_size_value(entry.size_bytes, false),
                    ),
                    (
                        "allocated",
                        self.t("占用空间", "On disk"),
                        self.preview_size_value(entry.allocated_bytes, true),
                    ),
                    (
                        "modified",
                        self.t("修改时间", "Modified"),
                        format_date(entry.modified),
                    ),
                    (
                        "created",
                        self.t("创建时间", "Created"),
                        format_date(entry.created),
                    ),
                    (
                        "added",
                        self.t("添加时间", "Added"),
                        format_date(entry.added),
                    ),
                    (
                        "opened",
                        self.t("上次打开", "Last opened"),
                        format_date(entry.last_opened),
                    ),
                ]
                .into_iter()
                .map(|(field, label, value)| self.preview_detail(field, label, value, cx)),
            )
            .children(self.render_preview_size_contents(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(theme::text_size(12.))
                                    .text_color(self.inspector_tokens().secondary)
                                    .child(self.t("路径", "Path")),
                            )
                            .child(self.preview_copy_button(
                                "path",
                                self.t("路径", "Path"),
                                Some(entry.path.display().to_string()),
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .text_size(theme::text_size(12.))
                            .line_height(theme::text_size(17.))
                            .line_clamp(3)
                            .overflow_hidden()
                            .child(entry.path.display().to_string()),
                    )
                    .map(|element| crate::ui_test::probe("preview-detail-path", element)),
            )
            .when_some(app_name, |d, name| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .w(theme::text_size(60.))
                                .flex_shrink_0()
                                .text_size(theme::text_size(12.))
                                .text_color(self.inspector_tokens().secondary)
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
            })
            .map(|element| crate::ui_test::probe("preview-details", element))
            .into_any_element();
        let skin = self.appearance.skin.clone();
        let template = skin
            .views
            .as_ref()
            .and_then(|v| v.preview.as_ref())
            .unwrap_or_else(|| {
                aether_core::skin_plugins::default_package()
                    .contributes
                    .skin
                    .views
                    .as_ref()
                    .unwrap()
                    .preview
                    .as_ref()
                    .unwrap()
            });
        use aether_core::skin_plugins::templates::Field;
        super::files::surfaces::fields(
            template,
            self.inspector_tokens(),
            1.,
            "preview",
            super::skin_templates::ItemState::default(),
            vec![
                (Field::Hero, hero),
                (Field::Metadata, metadata),
                (
                    Field::Kind,
                    div()
                        .text_size(theme::text_size(12.))
                        .text_color(self.inspector_tokens().secondary)
                        .child(kind_label(entry))
                        .into_any_element(),
                ),
                (
                    Field::Name,
                    div()
                        .text_size(theme::text_size(17.))
                        .child(entry.display_name.clone())
                        .into_any_element(),
                ),
                (Field::Actions, self.render_preview_actions(cx)),
            ],
        )
    }

    fn preview_background(&self) -> Rgba {
        if self.inspector_colors().is_some() {
            self.inspector_tokens().inset
        } else {
            color(ColorRole::SURFACE_CONTAINER)
        }
    }

    fn preview_hero(&self, height: f32) -> Div {
        div()
            .h(px(height))
            .min_h(px(height))
            .w_full()
            .flex_shrink_0()
            .rounded(px(self.geometry().preview_radius.into()))
            .overflow_hidden()
            .bg(self.preview_background())
            .flex()
            .items_center()
            .justify_center()
    }

    fn preview_copy_button(
        &self,
        field: &'static str,
        label: String,
        value: Option<String>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = format!("preview-copy-{field}");
        let available = value.is_some();
        let value = value.unwrap_or_default();
        let copied_message = self
            .t("{field}已复制", "{field} copied")
            .replace("{field}", &label);
        let copied = self
            .notice
            .current
            .as_ref()
            .is_some_and(|notice| notice.message == copied_message);
        IconButton::new(
            id.clone(),
            icon(if copied { "check" } else { "content_copy" }),
            self.t("复制{field}", "Copy {field}")
                .replace("{field}", &label),
        )
        .button_size(ButtonSize::ExtraSmall)
        .flex_shrink_0()
        .disabled(!available)
        .on_click(cx.listener(move |this, _, _, cx| {
            let result = this.native_clipboard.borrow_mut().write_text(&value);
            match result {
                Ok(()) => this.show_notice(copied_message.clone(), cx),
                Err(error) => this.error = Some(crate::i18n::display_error(error)),
            }
            cx.notify();
        }))
        .map(|element| {
            crate::ui_test::probe(
                id.clone(),
                div()
                    .id(SharedString::from(format!("{id}-quiet")))
                    .opacity(if copied { 1. } else { 0.45 })
                    .hover(|style| style.opacity(1.))
                    .child(element),
            )
        })
        .into_any_element()
    }

    fn preview_detail(
        &self,
        field: &'static str,
        label: String,
        value: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let template = self
            .appearance
            .skin
            .views
            .as_ref()
            .and_then(|v| v.detail.as_ref())
            .unwrap_or_else(|| {
                aether_core::skin_plugins::default_package()
                    .contributes
                    .skin
                    .views
                    .as_ref()
                    .unwrap()
                    .detail
                    .as_ref()
                    .unwrap()
            });
        use aether_core::skin_plugins::templates::Field;
        let copy = self.preview_copy_button(
            field,
            label.clone(),
            (value != "—").then_some(value.clone()),
            cx,
        );
        let body = super::files::surfaces::fields(
            template,
            self.inspector_tokens(),
            1.,
            &format!("detail-{field}"),
            super::skin_templates::ItemState::default(),
            vec![
                (Field::Title, div().child(label).into_any_element()),
                (
                    Field::Value,
                    div()
                        .min_w_0()
                        .line_clamp(2)
                        .child(value)
                        .into_any_element(),
                ),
                (Field::Copy, copy),
            ],
        );
        crate::ui_test::probe(
            format!("preview-detail-{field}"),
            div()
                .text_size(theme::text_size(12.))
                .line_height(theme::text_size(17.))
                .child(body),
        )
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
                aether_platform::workspace::open_with_options(&entry.path)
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
