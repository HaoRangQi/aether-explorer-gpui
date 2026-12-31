use super::{organize::Mode, *};
use crate::{ui_test::probe, views::icon};
use aether_core::{ai::AiPlan, operations::FileOperation, plans::PlanWarning};
use gpui_kit::prelude::*;
use gpui_kit_material::prelude::*;
use std::path::Path;

pub(super) fn leaf(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}
pub(super) fn row() -> Div {
    div().flex().items_center().gap_2().min_w_0()
}
pub(super) fn muted() -> Div {
    div()
        .text_size(px(13.))
        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
}
fn selection(yes: usize, total: usize) -> CheckboxState {
    if yes == 0 {
        CheckboxState::Unchecked
    } else if yes == total {
        CheckboxState::Checked
    } else {
        CheckboxState::Indeterminate
    }
}

impl Explorer {
    pub(super) fn setup_provider_button(&self, cx: &mut Context<Self>) -> AnyElement {
        probe(
            "organize-setup",
            MaterialButton::new("organize-setup")
                .variant(ButtonVariant::Tonal)
                .button_size(ButtonSize::Small)
                .labeled(self.t("配置 AI 提供商", "Set up an AI provider"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.close_dialog(window, cx);
                    this.page = crate::state::Page::Settings;
                    this.settings_section = 4;
                    this.clear_settings_search(window, cx);
                    this.workspace_focus.focus(window, cx);
                })),
        )
        .into_any_element()
    }

    pub(super) fn render_organizer(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.ai_settings.organizer;
        let ai = state.mode == Mode::Describe;
        let count = state.sources.len();
        if self.folder_shortcuts() {
            return div()
                .flex()
                .flex_col()
                .gap_3()
                .py_2()
                .child(
                    row()
                        .child(icon("folder").color(color(ColorRole::PRIMARY)))
                        .child(
                            div().font_weight(FontWeight::MEDIUM).child(
                                self.t("已选 {count} 个文件夹", "Selected folders: {count}")
                                    .replace("{count}", &self.dialog_selection.len().to_string()),
                            ),
                        ),
                )
                .child(muted().child(self.t(
                    "直接操作这些文件夹，不展开整理里面的文件。",
                    "Work with these folders without reorganizing their contents.",
                )))
                .child(self.selection_actions(true, cx))
                .when(count > 0 && count <= 5000, |body| {
                    body.child(
                        row().child(probe(
                            "organize-describe",
                            MaterialButton::new("organize-describe")
                                .variant(ButtonVariant::Text)
                                .button_size(ButtonSize::Small)
                                .labeled(self.t("用 AI 描述", "Describe with AI"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.choose_rule(Mode::Describe, window, cx)
                                })),
                        )),
                    )
                })
                .into_any_element();
        }
        if state.from_search && count == 0 {
            return muted()
                .py_3()
                .child(crate::i18n::tr(
                    "查找结果已变化，请回到“智能查找”重新选择“整理查找结果”。",
                ))
                .into_any_element();
        }
        let scope = if state.from_search {
            crate::i18n::tr("查找结果")
        } else if self.dialog_selection.is_empty() {
            self.t("当前筛选结果", "Filtered items")
        } else {
            self.t("已选项目", "Selection")
        };
        let mut body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                row()
                    .flex_wrap()
                    .children(
                        [
                            (Mode::Sort, "organize-type", self.t("按类型整理", "By type")),
                            (
                                Mode::Rename,
                                "organize-rename",
                                self.t("批量重命名", "Batch rename"),
                            ),
                            (
                                Mode::Recipe,
                                "organize-recipe",
                                self.t("本地规则", "Local rules"),
                            ),
                            (
                                Mode::Describe,
                                "organize-describe",
                                self.t("用 AI 描述", "Describe with AI"),
                            ),
                        ]
                        .into_iter()
                        .map(|(mode, id, label)| {
                            let active = mode == state.mode;
                            probe(
                                id,
                                MaterialButton::new(id)
                                    .button_size(ButtonSize::Small)
                                    .variant(if active {
                                        ButtonVariant::Filled
                                    } else {
                                        ButtonVariant::Text
                                    })
                                    .aria_selected(active)
                                    .labeled(label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        if !active {
                                            this.choose_rule(mode, window, cx)
                                        }
                                    })),
                            )
                        }),
                    )
                    .child(div().flex_1())
                    .child(muted().child(format!(
                        "{scope} · {}",
                        if count > 5000 {
                            "5000+".into()
                        } else {
                            count.to_string()
                        }
                    ))),
            )
            .when(self.dialog_busy, |d| {
                d.child(
                    super::super::expressive::wave_progress(
                        "ai-thinking",
                        self.t("正在准备计划", "Preparing your plan"),
                        None,
                    )
                    .growing_wave(std::time::Duration::from_secs(8))
                    .map(|v| probe("ai-thinking", v)),
                )
            });
        if count == 0 || count > 5000 {
            return body
                .child(muted().py_3().child(if count == 0 {
                    self.t(
                        "请在本地目录选择要整理的文件。",
                        "Select files in a local folder to organize them.",
                    )
                } else {
                    self.t(
                        "范围超过 5,000 项，请先缩小选区。",
                        "Narrow your selection to 5,000 items or fewer.",
                    )
                }))
                .into_any_element();
        }
        if state.mode == Mode::Recipe {
            body = body.child(self.recipe_editor(cx));
            if state.recipes_open || self.ai_plan.is_none() {
                return body.into_any_element();
            }
        }
        if !ai
            && state.mode != Mode::Recipe
            && !state.from_search
            && self.dialog_selection.iter().any(|entry| entry.is_dir)
        {
            let eligible = state
                .sources
                .iter()
                .filter(|s| s.regular && (state.mode == Mode::Rename || s.category.is_some()))
                .count();
            body = body.child(
                muted().child(
                    self.t(
                        "本次规则适用于 {count} 个文件，文件夹保持不变。",
                        "This rule applies to {count} files. Folders stay unchanged.",
                    )
                    .replace("{count}", &eligible.to_string()),
                ),
            );
        }
        if state.mode == Mode::Rename {
            body = body.child(self.numbering_fields(cx));
        }
        if let Some(plan) = &self.ai_plan {
            if crate::views::archive::ai_uses_archive(plan) {
                body = body.child(self.render_archive_provider(true, cx));
            }
            let trash = self.organize_trash_count();
            if trash > 0 {
                body = body.child(probe(
                    "organize-trash-consent",
                    MaterialCheckbox::new(
                        "organize-trash-consent",
                        crate::i18n::tr("确认将 {count} 项移到废纸篓，可能无法自动撤销。")
                            .replace("{count}", &trash.to_string()),
                    )
                    .show_label(true)
                    .checked(state.trash_confirmed)
                    .disabled(self.dialog_busy || state.editing.is_some())
                    .on_change(cx.listener(|this, checked, _, cx| {
                        this.ai_settings.organizer.trash_confirmed =
                            *checked == CheckboxState::Checked;
                        cx.notify();
                    })),
                ));
            }
            body = body.child(if plan.is_local() || plan.numbering().is_some() {
                self.render_overview(plan, cx)
            } else {
                self.render_review(plan, cx)
            });
        } else if ai {
            let provider = self.organize_provider();
            let message = if let Some(p) = provider {
                format!(
                    "{} · {}  ·  {}",
                    p.name,
                    p.model,
                    self.t(
                        "生成时发送要求、名称、类型和完整路径，不发送文件正文。",
                        "Sends the request, names, types and full paths, not file contents."
                    )
                )
            } else {
                self.t(
                    "请先在“设置 → AI 提供商”中选择模型。其他整理方式无需模型。",
                    "Select a model in Settings → AI providers. Other organizer modes work offline.",
                )
            };
            body = body
                .child(muted().child(message))
                .when(provider.is_none(), |d| {
                    d.child(self.setup_provider_button(cx))
                })
                .when_some(self.organize_root(), |d, root| {
                    d.child(muted().truncate().child(root.display().to_string()))
                })
                .when(
                    provider.is_some() && self.dialog_selection.is_empty(),
                    |d| {
                        d.child(probe(
                            "organize-consent",
                            MaterialCheckbox::new(
                                "organize-consent",
                                format!(
                                    "{} ({count})",
                                    self.t(
                                        "允许发送全部筛选结果的文件信息，含屏幕外项目",
                                        "Include all filtered items, including those off screen"
                                    )
                                ),
                            )
                            .show_label(true)
                            .checked(state.consent.as_ref() == provider)
                            .disabled(self.dialog_busy)
                            .on_change(cx.listener(
                                |this, checked, _, cx| {
                                    this.ai_settings.organizer.consent =
                                        if *checked == CheckboxState::Checked {
                                            this.organize_provider().cloned()
                                        } else {
                                            None
                                        };
                                    cx.notify();
                                },
                            )),
                        ))
                    },
                )
                .child(self.render_ai_instruction(cx));
        } else if !self.dialog_busy && self.dialog_error.is_none() {
            let text = if state.mode == Mode::Rename {
                self.t("按当前顺序从 1 开始编号，保留扩展名。文件夹和链接不参与。","Number files from 1 in the current order. Extensions are kept; folders and links are skipped.")
            } else if self.organize_root().is_none() {
                self.t(
                    "请在本地目录按类型整理。",
                    "Open a local folder to organize by type.",
                )
            } else {
                self.t("没有可归类的普通文件。文件夹、链接、隐藏文件和未知类型将保留原位。","No matching files. Folders, links, hidden files and unknown types stay in place.")
            };
            body = body.child(muted().child(text));
        }
        body.into_any_element()
    }

    fn numbering_fields(&self, cx: &mut Context<Self>) -> AnyElement {
        let digits = self.ai_settings.organizer.digits;
        row()
            .gap_3()
            .child(
                div().flex_1().min_w_0().child(probe(
                    "organize-prefix",
                    TextField::new("organize-prefix", &self.form["organize-prefix"])
                        .label(self.t("名称前缀", "Name prefix"))
                        .outlined()
                        .density(TextFieldDensity::Compact)
                        .placeholder(self.t("例如：上海旅行_", "Example: Trip_"))
                        .w_full(),
                )),
            )
            .child(
                div().w(px(296.)).flex_shrink_0().child(
                    ConnectedButtonGroup::new(
                        "organize-digits",
                        self.t("编号位数", "Number width"),
                    )
                    .options([("1", "1"), ("2", "01"), ("3", "001"), ("4", "0001")])
                    .selected(digits.to_string())
                    .required(true)
                    .segmented()
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        if let Ok(d) = value.parse() {
                            this.ai_settings.organizer.digits = d;
                            this.numbering_changed(cx);
                        }
                    }))
                    .map(|v| probe("organize-digits", v)),
                ),
            )
            .into_any_element()
    }

    pub(super) fn model_review_actions(
        &self,
        mut header: Div,
        plan: &AiPlan,
        cx: &mut Context<Self>,
    ) -> Div {
        if let Some(rule) = plan.numbering().cloned() {
            if let Some(button) = self.save_numbering(plan, cx) {
                header = header.child(button);
            }
            header = header.child(
                MaterialButton::new("reuse-numbering")
                    .button_size(ButtonSize::Small)
                    .variant(ButtonVariant::Text)
                    .labeled(self.t("复用编号规则", "Reuse numbering"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.choose_rule(Mode::Rename, window, cx);
                        this.ai_settings.organizer.digits = rule.digits;
                        this.form["organize-prefix"].update(cx, |input, cx| {
                            input.set_value(rule.prefix.clone(), window, cx)
                        });
                    }))
                    .map(|v| probe("reuse-numbering", v)),
            );
        }
        header = header.child(
            MaterialButton::new("revise-request")
                .button_size(ButtonSize::Small)
                .variant(ButtonVariant::Text)
                .labeled(self.t("修改要求", "Revise request"))
                .on_click(
                    cx.listener(|this, _, window, cx| this.choose_rule(Mode::Describe, window, cx)),
                ),
        );
        header
    }

    pub(crate) fn render_rename_review(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.plugin_workbench.rename_review.is_none() {
            return muted()
                .child(self.t(
                    "此建议已失效，没有改动文件。",
                    "These suggestions expired. No files changed.",
                ))
                .into_any_element();
        }
        let Some(plan) = &self.ai_plan else {
            return div().into_any_element();
        };
        let Some(provider) = plan.plugin() else {
            return div().into_any_element();
        };
        div().flex().flex_col().gap_2()
            .child(muted().child(format!("{} {} · {} · {}", self.t("建议来自", "Suggested by"),provider.plugin_id,provider.version,provider.contribution_id)))
            .child(self.render_review(plan,cx))
            .child(muted().child(self.t("仅改动勾选项。遇到冲突会停止，已完成的改名可在操作历史逐项撤销。", "Only checked files change. A conflict stops the batch. Undo completed renames individually in History.")))
            .map(|v|probe("rename-review",v)).into_any_element()
    }

    pub(super) fn render_review(&self, plan: &AiPlan, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.ai_settings.organizer;
        let rows = plan.rows().collect::<Vec<_>>();
        let yes = plan.included_operations().count();
        let summary = if plan.is_local() && state.grouping() {
            let moved = rows
                .iter()
                .filter(|(op, on)| *on && matches!(op, FileOperation::Move { .. }))
                .count();
            format!(
                "{} {moved}  ·  {} {}  ·  {} {}",
                self.t("移动", "Move"),
                self.t("新建文件夹", "New folders"),
                yes - moved,
                self.t("保留原位", "Unchanged"),
                state.sources.len().saturating_sub(moved)
            )
        } else {
            format!("{} {yes}/{}", self.t("变更", "Changes"), rows.len())
        };
        let locked = self.dialog_busy || state.editing.is_some();
        let mut header = row()
            .child(probe(
                "organize-select-all",
                MaterialCheckbox::new("organize-select-all", self.t("全选", "Select all"))
                    .state(selection(yes, rows.len()))
                    .disabled(locked || rows.is_empty())
                    .on_change(cx.listener(|this, checked, _, cx| {
                        if let Some(plan) = &mut this.ai_plan {
                            this.ai_settings.organizer.trash_confirmed = false;
                            plan.select_all(*checked == CheckboxState::Checked);
                        }
                        cx.notify();
                    })),
            ))
            .child(muted().child(summary))
            .child(div().flex_1());
        if plan.is_model() {
            header = self.model_review_actions(header, plan, cx);
        } else {
            header = header.child(muted().child(self.t("仅在本机处理", "On this device only")));
        }
        let mut list = div()
            .id("organize-review")
            .flex()
            .flex_col()
            .max_h(px(match (state.mode, state.editing.is_some()) {
                (Mode::Rename | Mode::Recipe, true) => 112.,
                (_, true) => 152.,
                (Mode::Rename | Mode::Recipe, false) => 156.,
                (Mode::Sort, false) => 212.,
                _ => 236.,
            }))
            .overflow_y_scroll()
            .rounded(px(14.))
            .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
            .px_2();
        let mut sections = Vec::new();
        let mut index = 0;
        while index < rows.len() {
            let (op, included) = rows[index];
            if plan.is_local() && state.grouping() {
                let end = match op {
                    FileOperation::CreateDirectory { parent, name } => Some(parent.join(name)),
                    FileOperation::Move { target_dir, .. } => Some(target_dir.clone()),
                    _ => None,
                };
                if let Some(folder) = end {
                    let new = matches!(op, FileOperation::CreateDirectory { .. });
                    let start = index + usize::from(new);
                    let end = start + rows[start..].iter().take_while(|(op, _)| {
                        matches!(op, FileOperation::Move { target_dir, .. } if *target_dir == folder)
                    }).count();
                    let checked = rows[start..end].iter().filter(|(_, on)| *on).count();
                    let expanded = !state.collapsed.contains(&index);
                    let name = leaf(&folder);
                    let group_start = index;
                    let mut group = row()
                        .h(px(44.))
                        .flex_shrink_0()
                        .child(probe(
                            ("organize-group", index),
                            MaterialCheckbox::new(("organize-group", index), name.clone())
                                .show_label(false)
                                .state(selection(checked, end - start))
                                .disabled(locked)
                                .on_change(cx.listener(move |this, checked, _, cx| {
                                    if let Some(plan) = &mut this.ai_plan {
                                        this.ai_settings.organizer.trash_confirmed = false;
                                        for i in start..end {
                                            plan.select_step(i, *checked == CheckboxState::Checked);
                                        }
                                    }
                                    cx.notify();
                                })),
                        ))
                        .child(
                            MaterialButton::new(("organize-expand", index))
                                .accessibility_label(format!("{name} · {checked}/{}", end - start))
                                .button_size(ButtonSize::Small)
                                .variant(ButtonVariant::Text)
                                .flex_1()
                                .min_w_0()
                                .justify_start()
                                .icon(icon(if expanded {
                                    "expand_more"
                                } else {
                                    "chevron_right"
                                }))
                                .child(icon("folder").size(px(20.)))
                                .child(div().min_w_0().truncate().child(name.clone()))
                                .child(muted().child(format!("{checked}/{}", end - start)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let set = &mut this.ai_settings.organizer.collapsed;
                                    if !set.remove(&group_start) {
                                        set.insert(group_start);
                                    }
                                    cx.notify();
                                }))
                                .map(|v| probe(("organize-expand", index), v)),
                        )
                        .child(muted().child(if new {
                            self.t("新建文件夹", "New folder")
                        } else {
                            self.t("已有文件夹", "Existing folder")
                        }));
                    if new {
                        group = group.child(self.edit_name_button(index, name, cx));
                    }
                    let mut section = div().flex().flex_col().flex_shrink_0().child(group);
                    if expanded {
                        for (i, (step, on)) in rows.iter().enumerate().take(end).skip(start) {
                            section = section.child(self.review_row(i, step, *on, true, None, cx));
                        }
                    }
                    // 置顶用户刚打开的分类，其他分组保留勾选概况。
                    if state.display == overview::Display::Folder(index) {
                        list = list.child(section);
                    } else {
                        sections.push(section);
                    }
                    index = end;
                    continue;
                }
            }
            list = list.child(self.review_row(
                index,
                op,
                included,
                false,
                plan.step_warning(index),
                cx,
            ));
            index += 1;
        }
        list = list.children(sections);
        if rows.is_empty() {
            list = list.child(
                muted()
                    .py_3()
                    .child(self.t("无需更改。", "No changes needed.")),
            );
        }
        if !state.skipped.is_empty() {
            let skipped = &state.skipped;
            let show = state.show_skipped;
            list = list.child(
                MaterialButton::new("organize-skipped")
                    .button_size(ButtonSize::Small)
                    .variant(ButtonVariant::Text)
                    .justify_start()
                    .flex_shrink_0()
                    .icon(icon(if show { "expand_more" } else { "chevron_right" }))
                    .labeled(format!(
                        "{} · {}",
                        self.t(
                            "保留原位（不适用或同名）",
                            "Unchanged (not eligible or conflict)"
                        ),
                        skipped.len()
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ai_settings.organizer.show_skipped = !show;
                        cx.notify();
                    })),
            );
            if show {
                list = list.children(
                    skipped
                        .iter()
                        .map(|path| muted().pl_4().py_1().flex_shrink_0().child(leaf(path))),
                );
            }
        }
        let mut review = div().flex().flex_col().gap_1().child(header).child(list);
        if state.editing.is_some() {
            review = review.child(
                row()
                    .pt_2()
                    .child(
                        div().flex_1().min_w_0().child(probe(
                            "organize-name",
                            TextField::new("organize-name", &self.form["organize-name"])
                                .outlined()
                                .density(TextFieldDensity::Compact)
                                .w_full()
                                .label(self.t("目标名称", "Destination name"))
                                .disabled(self.dialog_busy),
                        )),
                    )
                    .child(
                        MaterialButton::new("discard-edit")
                            .button_size(ButtonSize::Small)
                            .variant(ButtonVariant::Text)
                            .labeled(self.t("取消修改", "Discard"))
                            .disabled(self.dialog_busy)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai_settings.organizer.editing = None;
                                this.dialog_error = None;
                                cx.notify();
                            })),
                    )
                    .child(probe(
                        "apply-edit",
                        MaterialButton::new("apply-edit")
                            .button_size(ButtonSize::Small)
                            .variant(ButtonVariant::Tonal)
                            .labeled(self.t("更新预览", "Update preview"))
                            .disabled(self.dialog_busy)
                            .on_click(cx.listener(|this, _, _, cx| this.apply_organize_edit(cx))),
                    )),
            );
        }
        review.into_any_element()
    }

    fn edit_name_button(&self, index: usize, name: String, cx: &mut Context<Self>) -> AnyElement {
        probe(
            ("organize-edit", index),
            IconButton::new(
                ("organize-edit", index),
                icon("edit"),
                format!("{} {name}", self.t("修改名称", "Edit name")),
            )
            .button_size(ButtonSize::ExtraSmall)
            .disabled(self.dialog_busy || self.ai_settings.organizer.editing.is_some())
            .on_click(cx.listener(move |this, _, window, cx| {
                this.ai_settings.organizer.editing = Some(index);
                this.dialog_error = None;
                this.form["organize-name"]
                    .update(cx, |input, cx| input.set_value(name.clone(), window, cx));
                this.form["organize-name"]
                    .focus_handle(cx)
                    .focus(window, cx);
                cx.notify();
            })),
        )
        .into_any_element()
    }

    fn review_row(
        &self,
        index: usize,
        op: &FileOperation,
        included: bool,
        nested: bool,
        warning: Option<PlanWarning>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paths = |paths: &[PathBuf]| {
            paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(" · ")
        };
        let (source, target, editable, details) = match op {
            FileOperation::Rename { source, new_name } => {
                let name = new_name.to_string_lossy().into_owned();
                (
                    leaf(source),
                    name.clone(),
                    Some(name),
                    format!(
                        "{} → {}",
                        source.display(),
                        source.with_file_name(new_name).display()
                    ),
                )
            }
            FileOperation::Move {
                sources,
                target_dir,
            } => (
                leaf(&sources[0]),
                format!("{}/", leaf(target_dir)),
                None,
                format!(
                    "{} → {}",
                    paths(sources),
                    target_dir
                        .join(sources[0].file_name().unwrap_or_default())
                        .display()
                ),
            ),
            FileOperation::CreateDirectory { parent, name } => (
                self.t("新建文件夹", "Create folder"),
                name.to_string_lossy().into_owned(),
                Some(name.to_string_lossy().into_owned()),
                parent.join(name).display().to_string(),
            ),
            FileOperation::Trash { sources } => (
                leaf(&sources[0]),
                self.t("移到废纸篓", "Move to Trash"),
                None,
                format!(
                    "{} → {}",
                    paths(sources),
                    self.t("移到废纸篓", "Move to Trash")
                ),
            ),
            FileOperation::Compress { sources, output } => (
                format!("{} · {}", self.t("压缩", "Compress"), sources.len()),
                leaf(output),
                Some(leaf(output)),
                format!("{} → {}", paths(sources), output.display()),
            ),
            _ => unreachable!("only approved plan operations can be reviewed"),
        };
        let (target, details) = match warning {
            Some(PlanWarning::MoveToAnotherFolder) => {
                let action = crate::i18n::tr("跨目录移动");
                (
                    format!("{action} · {target}"),
                    format!("{action}：{details}"),
                )
            }
            Some(PlanWarning::Trash) => {
                let caution = crate::i18n::tr("可能无法自动撤销");
                (
                    format!("{target} · {caution}"),
                    format!("{details} · {caution}"),
                )
            }
            None => (target, details),
        };
        let expanded = self.ai_settings.organizer.detail == Some(index);
        let danger = matches!(op, FileOperation::Trash { .. });
        let tone = if danger {
            ColorRole::ERROR
        } else {
            ColorRole::PRIMARY
        };
        let check =
            MaterialCheckbox::new(("organize-check", index), format!("{source} → {target}"))
                .show_label(false)
                .checked(included)
                .disabled(self.dialog_busy || self.ai_settings.organizer.editing.is_some())
                .on_change(cx.listener(move |this, state, _, cx| {
                    if let Some(plan) = &mut this.ai_plan {
                        this.ai_settings.organizer.trash_confirmed = false;
                        plan.select_step(index, *state == CheckboxState::Checked);
                    }
                    cx.notify();
                }));
        let caption = row()
            .flex_1()
            .text_size(px(14.))
            .child(div().min_w_0().flex_1().truncate().child(source))
            .when(!nested, |d| {
                d.child(icon("arrow_forward").size(px(16.))).child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color(tone))
                        .child(target),
                )
            });
        let mut line = row()
            .h(px(40.))
            .when(nested, |r| r.pl_8())
            .child(probe(("organize-check", index), check))
            .child(
                MaterialButton::new(("organize-detail", index))
                    .button_size(ButtonSize::Small)
                    .variant(ButtonVariant::Text)
                    .flex_1()
                    .min_w_0()
                    .justify_start()
                    .text_color(color(if included {
                        ColorRole::ON_SURFACE
                    } else {
                        ColorRole::ON_SURFACE_VARIANT
                    }))
                    .child(caption)
                    .child(
                        icon(if expanded {
                            "expand_less"
                        } else {
                            "expand_more"
                        })
                        .size(px(16.)),
                    )
                    .accessibility_label(details.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ai_settings.organizer.detail = (!expanded).then_some(index);
                        cx.notify();
                    }))
                    .map(|v| probe(("organize-detail", index), v)),
            );
        if let Some(name) = editable {
            line = line.child(self.edit_name_button(index, name, cx));
        }
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(line)
            .when(nested && expanded, |d| {
                d.children(self.review_destinations(index, op, cx))
            })
            .when(expanded, |d| d.child(muted().px_4().py_2().child(details)))
            .into_any_element()
    }

    fn review_destinations(
        &self,
        index: usize,
        op: &FileOperation,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let FileOperation::Move { target_dir, .. } = op else {
            return None;
        };
        let mut seen = HashSet::new();
        let mut buttons = row()
            .pl_4()
            .pb_2()
            .flex_wrap()
            .child(muted().child(self.t("改分到", "Move instead to")));
        for (peer, (candidate, _)) in self.ai_plan.as_ref()?.rows().enumerate() {
            if let FileOperation::Move {
                target_dir: folder, ..
            } = candidate
                && folder != target_dir
                && seen.insert(folder)
            {
                buttons = buttons.child(
                    MaterialButton::new(("organize-destination", peer))
                        .button_size(ButtonSize::Small)
                        .variant(ButtonVariant::Tonal)
                        .labeled(leaf(folder))
                        .disabled(self.dialog_busy || self.ai_settings.organizer.editing.is_some())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.revise_review(move |plan| plan.regrouped(index, peer), cx)
                        }))
                        .map(|v| probe(("organize-destination", peer), v)),
                );
            }
        }
        (!seen.is_empty()).then(|| buttons.into_any_element())
    }
}
