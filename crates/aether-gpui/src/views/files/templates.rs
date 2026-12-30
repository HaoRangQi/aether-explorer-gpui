//! 真实 FileEntry 到受限字段的只读绑定；不复制选择或文件操作。
use super::*;
use crate::views::skin_templates::{Canvas, ItemState};
use aether_core::skin_plugins::templates::{Field, Node};

impl Explorer {
    pub(super) fn render_file_template(
        &mut self,
        pane_index: usize,
        entry: &FileEntry,
        template: &Node,
        viewport: Option<Size<Pixels>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pane = &self.tab().panes[pane_index];
        let selected = pane.selection.selected.contains(&entry.key);
        let focused = self.tab().active_pane() == pane_index
            && pane.tree.focus.as_ref().or(pane.selection.focused.as_ref()) == Some(&entry.key);
        let grid = viewport.is_some();
        let media = grid && crate::views::appearance::media_thumbnail_supported(entry);
        let zoom = self.file_zoom_factor_for(pane_index);
        let compact = viewport.is_some_and(|v| v.height < px(136.));
        let id = format!(
            "{}-{}-{}",
            if grid { "grid" } else { "list" },
            pane.id,
            entry.key.0.stable_key()
        );
        let canvas = Canvas {
            state: ItemState {
                selected,
                focused,
                directory: entry.is_dir,
                media,
            },
            scale: zoom,
            tokens: theme::tokens(),
            id: &id,
        };
        let opacity = file_content_opacity(&entry.display_name, selected);
        let text = |value: String, size: f32, primary: bool, row: bool| {
            div()
                .min_w_0()
                .when(row && primary, |d| d.flex_1())
                .when(!row, |d| d.w_full().flex_shrink_0())
                .truncate()
                .text_size(theme::text_size(size))
                .line_height(theme::text_size(size + 2.))
                .when(primary, |d| {
                    d.opacity(opacity)
                        .font_weight(theme::font_weight(if selected || grid {
                            FontWeight::SEMIBOLD
                        } else if entry.is_dir {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        }))
                })
                .when(!primary, |d| {
                    d.text_color(if selected {
                        theme::tokens().selected_fg
                    } else {
                        theme::tokens().secondary
                    })
                })
                .child(value)
                .into_any_element()
        };
        let body = canvas.draw(template, |bind, size, row| {
            let primary = bind == Field::Name;
            let font = f32::from(size.unwrap_or(if primary { 13 } else { 10 })) * zoom.max(1.);
            Some(match bind {
                Field::Icon => {
                    if let Some(viewport) = viewport.filter(|_| size.is_none()) {
                        let width = (f32::from(viewport.width) - 20. * zoom).max(24.);
                        let height = (f32::from(viewport.height)
                            - if compact { 48. } else { 90. } * zoom)
                            .max(24.);
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h(px(24.))
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity(opacity)
                            .child(self.thumbnail_element_sized(
                                entry,
                                width,
                                height,
                                if media {
                                    ObjectFit::Cover
                                } else {
                                    ObjectFit::Contain
                                },
                                cx,
                            ))
                            .into_any_element()
                    } else {
                        let base = if grid {
                            48
                        } else if self.settings.string("listDensity") == "ultra" {
                            18
                        } else {
                            24
                        };
                        self.thumbnail_element(
                            entry,
                            (f32::from(size.unwrap_or(base)) * zoom).max(16.),
                            cx,
                        )
                    }
                }
                Field::Tags => {
                    self.file_tag_marks(&entry.key.0, &format!("template-{id}"), zoom)?
                }
                Field::Name => text(entry.display_name.clone(), font, true, row),
                Field::Size => text(format_entry_size(entry), font, false, row),
                Field::Kind => text(kind_label(entry), font, false, row),
                Field::Modified | Field::Created => {
                    if grid
                        && (compact
                            || media
                            || viewport.is_some_and(|v| v.height < px(200.))
                            || matches!(entry.key.0, aether_core::Location::Snapshot(_)))
                    {
                        return None;
                    }
                    text(
                        format_date(if bind == Field::Modified {
                            entry.modified
                        } else {
                            entry.created
                        }),
                        font,
                        false,
                        row,
                    )
                }
                Field::Detail => {
                    if compact {
                        return None;
                    }
                    text(
                        if entry.is_dir && entry.size_bytes.is_none() {
                            kind_label(entry)
                        } else {
                            format!("{} · {}", kind_label(entry), format_entry_size(entry))
                        },
                        font,
                        false,
                        row,
                    )
                }
                _ => return None,
            })
        });
        div()
            .min_w_0()
            .when(grid, |d| {
                d.size_full()
                    .flex()
                    .flex_col()
                    .p(px(8. * zoom))
                    // 勾选框是固定宿主控件，模板只能在其下方排版，缩小时也保留命中区。
                    .when(
                        self.settings.bool("listCheckboxes")
                            && viewport.is_some_and(|v| v.height >= px(106.)),
                        |d| d.pt(px((36. * zoom).max(36.))),
                    )
                    .when(
                        self.settings.bool("listCheckboxes")
                            && viewport.is_some_and(|v| v.height < px(106.)),
                        |d| d.pr(px((38. * zoom).max(38.))),
                    )
                    .overflow_hidden()
            })
            .when(!grid, |d| d.flex().items_center().flex_1())
            .child(body)
            .into_any_element()
    }
}
