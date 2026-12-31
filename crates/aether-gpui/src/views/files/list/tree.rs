use super::*;
use crate::state::list_tree::{Notice, same_entry};
use crate::views::file_actions::FileActionTarget;

impl Explorer {
    pub(super) fn tree_disclosure(
        &self,
        index: usize,
        entry: &FileEntry,
        depth: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pane = &self.tab().panes[index];
        let zoom = self.file_zoom_factor_for(index);
        let width = self.list_column_width(Column::Name) * zoom;
        let indent = depth as f32 * 16. * zoom;
        let limit = (width - (120. * zoom).max(74.)).max(0.);
        let side = (20. * zoom).max(14.);
        let gutter = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_end()
            .h_full()
            .w(px(side + indent.min(limit)))
            .when(indent > limit && limit >= 14., |d| {
                d.child(
                    div()
                        .text_size(theme::text_size(10.))
                        .text_color(theme::tokens().secondary)
                        .child(format!("{}", depth + 1)),
                )
            });
        if !pane.tree.expandable(entry) {
            return gutter.child(div().w(px(side))).into_any_element();
        }
        let expanded = pane.tree.roots.branch(&entry.path).is_some();
        let label = if expanded {
            self.t("收起", "Collapse")
        } else {
            self.t("展开", "Expand")
        };
        let id = format!("tree-toggle-{}-{}", pane.id, entry.key.0.stable_key());
        let folder = entry.clone();
        let arrow = div()
            .id(id.clone())
            .role(accesskit::Role::Button)
            .aria_expanded(expanded)
            .aria_label(format!("{label} {}", entry.display_name))
            .w(px(side))
            .h_full()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_color(if pane.selection.selected.contains(&entry.key) {
                theme::tokens().selected_fg.opacity(0.82)
            } else {
                theme::tokens().secondary.opacity(0.82)
            })
            .hover(|s| s.text_color(color(ColorRole::PRIMARY)))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                cx.stop_propagation();
                if event.click_count() > 1 {
                    return;
                }
                this.activate_file_pane(index, window, cx);
                this.focus.focus(window, cx);
                this.toggle_branch(index, &folder, false, cx);
            }))
            .child(
                icon(if expanded {
                    "expand_more"
                } else {
                    "chevron_right"
                })
                .size(px((16. * zoom).max(13.))),
            );
        gutter
            .child(crate::ui_test::probe(id, arrow))
            .into_any_element()
    }

    pub(crate) fn browse_entry(
        &mut self,
        index: usize,
        entry: &FileEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.press_directory_click();
        self.activate_file_pane(index, window, cx);
        self.pointer.marquee = None;
        self.tab_mut().pane_mut().browse(entry.key.clone());
        self.focus.focus(window, cx);
        self.refresh_sidebar_tags(cx);
        self.load_preview(window, cx);
        cx.notify();
    }

    pub(super) fn render_tree_child(
        &mut self,
        index: usize,
        entry: FileEntry,
        depth: usize,
        columns: &[RowColumn],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pane = &self.tab().panes[index];
        let focused =
            index == self.tab().active_pane() && pane.tree.focus.as_ref() == Some(&entry.key);
        let id = format!("tree-child-{}-{}", pane.id, entry.key.0.stable_key());
        let zoom = self.file_zoom_factor_for(index);
        let hint = self.t(
            "仅浏览，进入所在文件夹后可选择",
            "Browse only. Enter the enclosing folder to select.",
        );
        let level = self.t("层级", "Level");
        let path = entry.path.display().to_string();
        let left = entry.clone();
        let right = entry.clone();
        let mut cells = Vec::new();
        if self.settings.bool("listCheckboxes") {
            cells.push(div().w(px(36. * zoom)).flex_shrink_0().into_any_element());
        }
        cells.extend(
            columns
                .iter()
                .map(|&c| self.render_list_cell(index, &entry, c, depth, None, cx)),
        );
        let fields = self.file_frame(
            index,
            Some(&entry.key.0.stable_key()),
            cells,
            self.settings.bool("listCheckboxes"),
            false,
            focused,
        );
        // 子行不注册勾选、起拖、外部载荷或根行命中。落点不交给外层的当前目录。
        let row = div()
            .id(id.clone())
            .role(accesskit::Role::Button)
            .aria_label(format!("{path} · {level} {} · {hint}", depth + 1))
            .when(focused, |d| d.aria_active_descendant())
            .w_full()
            .h(px(self.row_pitch_for(index)))
            .px(px(12. * zoom))
            .flex()
            .items_center()
            .text_size(theme::text_size((13. * zoom).max(13.)))
            .text_color(theme::tokens().text)
            .rounded(px(6.))
            .border_1()
            .border_color(if focused {
                color(ColorRole::PRIMARY).opacity(0.67)
            } else {
                rgba(0)
            })
            .hover(|s| s.bg(theme::tokens().hover_bg))
            .cursor_pointer()
            .on_drop(|_: &FileDrag, _, cx| cx.stop_propagation())
            .on_drop(|_: &ExternalPaths, _, cx| cx.stop_propagation())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.browse_entry(index, &left, window, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, window, cx| {
                    this.browse_entry(index, &right, window, cx);
                    this.pointer.context_target = FileActionTarget::Browse;
                    if this.settings.bool("useSystemContextMenu") {
                        cx.stop_propagation();
                        this.native_context_menu(window, cx);
                    }
                }),
            )
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                cx.stop_propagation();
                if event.is_keyboard() {
                    this.browse_entry(index, &entry, window, cx);
                }
                if (event.click_count() == 2 || event.is_keyboard())
                    && this
                        .tab()
                        .pane()
                        .browsed()
                        .is_some_and(|e| same_entry(e, &entry))
                {
                    this.activate_entry(index, entry.clone(), window, cx);
                }
            }))
            .child(fields);
        crate::ui_test::probe(
            id.clone(),
            MaterialTooltip::plain(
                format!("{id}-path"),
                format!(
                    "{path}
{hint}"
                ),
            )
            .trigger(row),
        )
    }

    pub(super) fn render_tree_notice(
        &self,
        index: usize,
        folder: FileEntry,
        notice: Notice,
        depth: usize,
        columns: &[RowColumn],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let message = match notice {
            Notice::Loading => self.t("正在读取…", "Loading…"),
            Notice::Empty => self.t("空文件夹", "Empty folder"),
            Notice::Partial => self.t("部分项目无法读取 · 重试", "Some items unavailable · Retry"),
            Notice::Failed => self.t("无法读取文件夹 · 重试", "Folder unavailable · Retry"),
            Notice::Unwatched => self.t("未自动更新 · 刷新", "Live updates unavailable · Refresh"),
        };
        let retry = !matches!(notice, Notice::Loading | Notice::Empty);
        let zoom = self.file_zoom_factor_for(index);
        let before = columns
            .iter()
            .take_while(|c| c.column != Column::Name)
            .map(|c| c.width)
            .sum::<f32>();
        let indent = before
            + 48.
            + 16. * depth.min(3) as f32
            + if self.settings.bool("listCheckboxes") {
                36.
            } else {
                0.
            };
        div()
            .id(format!(
                "tree-notice-{}-{}",
                index,
                folder.key.0.stable_key()
            ))
            .w_full()
            .h(px(self.row_pitch_for(index)))
            .pl(px(indent * zoom))
            .flex()
            .items_center()
            .text_size(theme::text_size((12. * zoom).max(12.)))
            .text_color(theme::tokens().secondary)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_drop(|_: &FileDrag, _, cx| cx.stop_propagation())
            .on_drop(|_: &ExternalPaths, _, cx| cx.stop_propagation())
            .when(retry, |d| {
                d.role(accesskit::Role::Button)
                    .aria_label(message.clone())
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_branch(index, &folder, true, cx)
                    }))
            })
            .child(div().truncate().child(message))
            .into_any_element()
    }
}
