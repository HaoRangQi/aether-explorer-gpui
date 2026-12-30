use super::{
    review::{leaf, muted, row},
    *,
};
use crate::{
    i18n::tr,
    ui_test::probe,
    views::{appearance::file_icons, icon},
};
use aether_core::{ai::AiPlan, operations::FileOperation as Op};
use gpui_kit::prelude::*;
use gpui_kit_material::prelude::*;
use std::path::Path;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Display {
    #[default]
    After,
    Before,
    Details,
    Folder(usize),
    Retained,
}

struct Destination<'a> {
    path: &'a Path,
    first: usize,
    count: usize,
    symbol: Option<&'static str>,
}

impl Explorer {
    pub(super) fn render_overview(&self, plan: &AiPlan, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.ai_settings.organizer;
        let display = state.display;
        let sort = state.grouping();
        let mut header = row()
            .child(
                icon(if sort {
                    "folder_open"
                } else {
                    "drive_file_rename_outline"
                })
                .size(px(20.)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if let [file] = state.sources.as_slice() {
                        leaf(&file.path)
                    } else {
                        self.organize_root()
                            .map(|path| leaf(&path))
                            .unwrap_or_else(|| tr("已选项目"))
                    }),
            );
        if state.mode == organize::Mode::Rename
            && let Some(button) = self.save_numbering(plan, cx)
        {
            header = header.child(button);
        }
        for (mode, id, text) in [
            (Display::Before, "organize-before", "整理前"),
            (Display::After, "organize-after", "整理后"),
            (
                Display::Details,
                "organize-details",
                if sort { "调整去向" } else { "逐项调整" },
            ),
        ] {
            if mode == Display::Before && !sort {
                continue;
            }
            let active = mode == display
                || (mode == Display::After && display == Display::Retained)
                || (mode == Display::Details && matches!(display, Display::Folder(_)));
            header = header.child(probe(
                id,
                MaterialButton::new(id)
                    .button_size(ButtonSize::Small)
                    .variant(if active {
                        ButtonVariant::Tonal
                    } else {
                        ButtonVariant::Text
                    })
                    .aria_selected(active)
                    .when(active, |button| button.icon(icon("check")))
                    .disabled(state.editing.is_some() || self.dialog_busy)
                    .labeled(tr(text))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let state = &mut this.ai_settings.organizer;
                        state.display = mode;
                        state.collapsed.clear();
                        state.detail = None;
                        state.show_skipped = false;
                        cx.notify();
                    })),
            ));
        }
        let mut panel = div().flex().flex_col().gap_2().child(header);
        if matches!(display, Display::Details | Display::Folder(_)) {
            return panel.child(self.render_review(plan, cx)).into_any_element();
        }
        if !plan.is_local() {
            panel = panel.child(self.model_review_actions(row().child(div().flex_1()), plan, cx));
        }
        let contents = if !sort {
            self.numbered_preview(plan)
        } else if matches!(display, Display::Before | Display::Retained) {
            // 最多 5,000 个候选，只为视口内的文件生成控件。
            let retained = display == Display::Retained;
            let moved = plan
                .rows()
                .filter_map(|(op, on)| match op {
                    Op::Move { sources, .. } if on && retained => sources.first(),
                    _ => None,
                })
                .collect::<HashSet<_>>();
            let indices = state
                .sources
                .iter()
                .enumerate()
                .filter_map(|(i, source)| (!moved.contains(&source.path)).then_some(i))
                .collect::<Vec<_>>();
            let height = indices.len().min(5) as f32 * 36.;
            let weak = cx.entity().downgrade();
            uniform_list(
                if retained {
                    "organize-retained-list"
                } else {
                    "organize-source-list"
                },
                indices.len(),
                move |range, _, cx| {
                    weak.update(cx, |this, _| {
                        let sources = &this.ai_settings.organizer.sources;
                        range
                            .filter_map(|i| sources.get(indices[i]))
                            .map(|source| {
                                let label = if retained {
                                    tr("保留原位")
                                } else {
                                    source.category.clone().unwrap_or_else(|| tr("保留原位"))
                                };
                                row()
                                    .h(px(36.))
                                    .child(icon(source.symbol).size(px(18.)))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .child(leaf(&source.path)),
                                    )
                                    .child(muted().child(label))
                            })
                            .collect()
                    })
                    .unwrap_or_default()
                },
            )
            .h(px(height))
            .w_full()
            .into_any_element()
        } else {
            self.destination_preview(plan, cx)
        };
        panel
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .rounded(px(18.))
                    .px_4()
                    .py_3()
                    .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                    .child(contents),
            )
            .into_any_element()
    }

    fn numbered_preview(&self, plan: &AiPlan) -> AnyElement {
        let total = plan.included_operations().count();
        div()
            .flex()
            .flex_col()
            .children(
                plan.rows()
                    .filter_map(|(op, included)| {
                        let Op::Rename { source, new_name } = op else {
                            return None;
                        };
                        included.then(|| {
                            row()
                                .h(px(40.))
                                .child(icon("draft").size(px(18.)))
                                .child(div().min_w_0().flex_1().truncate().child(leaf(source)))
                                .child(icon("arrow_forward").size(px(18.)))
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(new_name.to_string_lossy().into_owned()),
                                )
                        })
                    })
                    .take(3),
            )
            .when(total > 3, |d| {
                d.child(
                    muted()
                        .child(tr("另有 {count} 项").replace("{count}", &(total - 3).to_string())),
                )
            })
            .when(total == 0, |d| d.child(muted().child(tr("无需更改。"))))
            .into_any_element()
    }

    fn destination_preview(&self, plan: &AiPlan, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.ai_settings.organizer;
        let mut groups: Vec<Destination<'_>> = Vec::new();
        let mut new = 0;
        let mut moved = 0;
        let mut start = None;
        let symbols = state
            .sources
            .iter()
            .map(|source| (&source.path, source.symbol))
            .collect::<std::collections::HashMap<_, _>>();
        let mut retained = state.skipped.first().map(|p| p.as_path());
        for (i, (op, on)) in plan.rows().enumerate() {
            match op {
                Op::CreateDirectory { .. } => {
                    new += usize::from(on);
                    start = Some(i);
                }
                Op::Move {
                    target_dir,
                    sources,
                } => {
                    if groups.last().is_none_or(|g| g.path != target_dir) {
                        groups.push(Destination {
                            path: target_dir,
                            first: start.take().unwrap_or(i),
                            count: 0,
                            symbol: None,
                        });
                    }
                    if on {
                        moved += sources.len();
                        let group = groups.last_mut().unwrap();
                        let symbol = sources.first().and_then(|p| symbols.get(p)).copied();
                        if group.count == 0 {
                            group.symbol = symbol;
                        } else if group.symbol != symbol {
                            group.symbol = None;
                        }
                        group.count += sources.len();
                    } else if retained.is_none() {
                        retained = sources.first().map(|p| p.as_path());
                    }
                }
                _ => {}
            }
        }
        let kept = state.sources.len().saturating_sub(moved);
        let indices = groups.iter().map(|group| group.first).collect::<Vec<_>>();
        let mut tiles = div()
            .id("organize-tiles")
            .max_h(px(164.))
            .overflow_y_scroll()
            .flex()
            .flex_wrap()
            .justify_center();
        for (idx, group) in groups.iter().enumerate() {
            if group.count == 0 {
                continue;
            }
            let title = leaf(group.path);
            let caption = tr("{count} 个文件").replace("{count}", &group.count.to_string());
            let key = group.first;
            let others = indices
                .iter()
                .copied()
                .filter(|i| *i != key)
                .collect::<HashSet<_>>();
            tiles = tiles.child(probe(
                ("organize-tile", idx),
                self.destination_button(idx, title, caption, true, group.symbol)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let state = &mut this.ai_settings.organizer;
                        state.display = Display::Folder(key);
                        state.collapsed = others.clone();

                        cx.notify();
                    })),
            ));
        }
        if kept > 0 {
            let title = if kept == 1 {
                retained.map(leaf).unwrap_or_else(|| tr("保留原位"))
            } else {
                tr("保留原位")
            };
            let caption = if kept == 1 {
                tr("保留原位")
            } else {
                tr("{count} 项").replace("{count}", &kept.to_string())
            };
            tiles = tiles.child(probe(
                "organize-retained",
                self.destination_button(groups.len(), title, caption, false, None)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let state = &mut this.ai_settings.organizer;
                        state.display = Display::Retained;
                        cx.notify();
                    })),
            ));
        }
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(tiles)
            .child(muted().text_center().child(format!(
                "{} {new}   ·   {} {kept}   ·   {}",
                tr("新建文件夹"),
                tr("保留原位"),
                tr("仅在本机处理")
            )))
            .into_any_element()
    }

    fn destination_button(
        &self,
        index: usize,
        title: String,
        caption: String,
        folder: bool,
        symbol: Option<&'static str>,
    ) -> gpui_kit::base::Button {
        let visual = if folder {
            div()
                .relative()
                .size(px(92.))
                .child(file_icons::preview(&self.file_icons.package, "folder", 92.))
                .when_some(symbol, |d, s| {
                    d.child(
                        div()
                            .absolute()
                            .right(px(2.))
                            .bottom(px(8.))
                            .size(px(30.))
                            .rounded(px(10.))
                            .flex()
                            .justify_center()
                            .items_center()
                            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                            .child(icon(s).size(px(21.)).color(color(ColorRole::ON_SURFACE))),
                    )
                })
                .into_any_element()
        } else {
            icon("inventory_2")
                .size(px(46.))
                .color(color(ColorRole::ON_SURFACE_VARIANT))
                .into_any_element()
        };
        gpui_kit::base::Button::new(("destination", index))
            .accessibility_label(format!("{title} · {caption}"))
            .border_2()
            .border_color(rgba(0))
            .focus_visible(|d| d.border_color(color(ColorRole::PRIMARY)))
            .w(px(190.))
            .h(px(148.))
            .flex_none()
            .rounded(px(16.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .px_2()
            .cursor_pointer()
            .hover(|d| d.bg(color(ColorRole::SURFACE_CONTAINER_HIGH)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(82.))
                    .child(visual),
            )
            .child(
                div()
                    .max_w_full()
                    .truncate()
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(
                row()
                    .child(muted().child(caption))
                    .child(icon("chevron_right").size(px(14.))),
            )
    }
}
