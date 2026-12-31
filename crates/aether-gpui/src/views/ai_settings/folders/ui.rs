//! 先展示方向和范围，再给出只读差异。只有预检成功才能进入第二次确认。
use super::*;
use crate::{
    state::projection::format_size,
    ui_test::probe,
    views::{
        ai_settings::review::{leaf, muted, row},
        icon,
    },
};
use gpui_kit::prelude::*;
use gpui_kit_material::prelude::*;

const PAGE: usize = 4;
fn button(id: impl Into<ElementId>, title: String, active: bool) -> MaterialButton {
    MaterialButton::new(id)
        .button_size(ButtonSize::Small)
        .variant(if active {
            ButtonVariant::Tonal
        } else {
            ButtonVariant::Text
        })
        .aria_selected(active)
        .labeled(title)
}
fn path_line(text: String) -> impl IntoElement {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(px(13.))
        .child(text)
}
fn path_label(path: &std::path::Path) -> String {
    let name = leaf(path);
    let Some(parent) = path.parent() else {
        return name;
    };
    format!("{name}   ·   {}", parent.display())
}
fn root_label(roots: &[PathBuf], i: usize) -> String {
    if let [a, b] = roots
        && a.file_name() == b.file_name()
    {
        let (first, second) = crate::state::transfer_target::directory_names(a, b);
        return if i == 0 { first } else { second };
    }
    leaf(&roots[i])
}
fn relative_label(path: &std::path::Path, roots: &[PathBuf]) -> String {
    let Some((i, root)) = roots
        .iter()
        .enumerate()
        .filter(|(_, root)| path.starts_with(root))
        .max_by_key(|(_, root)| root.components().count())
    else {
        return path_label(path);
    };
    let name = root_label(roots, i);
    let prefix = if roots
        .iter()
        .enumerate()
        .any(|(j, p)| j != i && leaf(p) == name)
    {
        format!("{} · {}", i + 1, name)
    } else {
        name
    };
    let parts = path
        .strip_prefix(root)
        .unwrap_or(path)
        .iter()
        .map(|s| s.to_string_lossy())
        .collect::<Vec<_>>();
    if parts.len() > 3 {
        format!("{prefix} / … / {}", parts[parts.len() - 2..].join(" / "))
    } else {
        format!("{prefix} / {}", parts.join(" / "))
    }
}
impl Explorer {
    pub(in crate::views::ai_settings) fn render_folder_tools(
        &self,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = &self.ai_settings.folders;
        let mut body = div().flex().flex_col().gap_2().min_w_0();
        let review = state.plan.is_some();
        if !review {
            let tools = [
                (
                    Tool::Search,
                    "folders-search",
                    self.t("全局搜索", "Global search"),
                ),
                (
                    Tool::Compare,
                    "folders-compare",
                    self.t("目录对比", "Compare"),
                ),
                (
                    Tool::Duplicates,
                    "folders-duplicates",
                    self.t("重复文件", "Duplicates"),
                ),
            ];
            body = body.child(row().flex_wrap().children(tools.into_iter().map(
                |(tool, id, label)| {
                    probe(
                        id,
                        button(id, label, state.tool == tool).on_click(cx.listener(
                            move |this, _, _, cx| {
                                if this.ai_settings.folders.tool == tool {
                                    return;
                                }
                                this.reset_folder_results(cx);
                                let state = &mut this.ai_settings.folders;
                                state.tool = tool;
                                if state.area == Area::Saved {
                                    state.area = Area::Current;
                                }
                            },
                        )),
                    )
                },
            )));
            if state.tool == Tool::Search {
                body = body.child(probe(
                    "folders-query",
                    TextField::new("folders-query", &self.form["smart-query"])
                        .label(self.t("名称、类型、时间或大小", "Name, type, date or size"))
                        .placeholder(self.t("例如：图片 > 1 MB", "For example: images > 1 MB"))
                        .outlined()
                        .density(TextFieldDensity::Compact)
                        .w_full(),
                ));
            }
            if state.tool != Tool::Compare {
                let areas = [
                    (
                        Area::Current,
                        "folders-current",
                        self.t("当前目录", "Current folder"),
                    ),
                    (Area::Open, "folders-open", self.t("全部窗格", "All panes")),
                    (Area::Home, "folders-home", self.t("个人目录", "Home")),
                ];
                body = body.child(row().flex_wrap().children(areas.into_iter().map(
                    |(area, id, label)| {
                        probe(
                            id,
                            button(id, label, state.area == area)
                                .disabled(
                                    (area == Area::Open && state.folders.len() < 2)
                                        || (area == Area::Current && state.folders.is_empty()),
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.reset_folder_results(cx);
                                    this.ai_settings.folders.area = area;
                                })),
                        )
                    },
                )));
            }
        }
        let scope = self.folder_settings(cx);
        if scope.roots.is_empty() {
            let hint = if state.tool == Tool::Compare {
                self.t(
                    "请在两个窗格中打开不同的本地目录。",
                    "Open different local folders in two panes.",
                )
            } else {
                self.t(
                    "选择个人目录，或先打开一个本地目录。",
                    "Choose Home or open a local folder first.",
                )
            };
            body = body.child(muted().py_3().child(hint));
        } else {
            let mut range = div()
                .flex()
                .flex_col()
                .gap_1()
                .rounded(px(12.))
                .p_3()
                .bg(color(ColorRole::SURFACE_CONTAINER));
            for (i, path) in scope.roots.iter().enumerate() {
                let label = if state.tool == Tool::Compare {
                    if i == 0 {
                        self.t("来源", "From")
                    } else {
                        self.t("目标", "To")
                    }
                } else {
                    (i + 1).to_string()
                };
                let full = path.display().to_string();
                let name = root_label(&scope.roots, i);
                let display = if name == leaf(path) {
                    path_label(path)
                } else {
                    name.clone()
                };
                let mut line = row().child(muted().child(label)).child(
                    div()
                        .id(("scan-root", i))
                        .role(accesskit::Role::Group)
                        .aria_label(name)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(13.))
                        .child(display)
                        .tooltip(move |w, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(full.clone()).build(w, cx)
                        }),
                );
                if state.tool == Tool::Compare && !review {
                    if i == 0 {
                        line = line.child(probe(
                            "folders-reverse",
                            IconButton::new(
                                "folders-reverse",
                                icon("swap_vert"),
                                self.t("反转方向", "Reverse direction"),
                            )
                            .button_size(ButtonSize::ExtraSmall)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.reset_folder_results(cx);
                                this.ai_settings.folders.reverse ^= true;
                            })),
                        ));
                    }
                    if i == usize::from(!state.reverse) && state.folders.len() > 2 {
                        line = line.child(probe(
                            "folders-next",
                            button("folders-next", self.t("换一栏", "Next pane"), false).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.reset_folder_results(cx);
                                    let state = &mut this.ai_settings.folders;
                                    state.target = 1 + state.target % (state.folders.len() - 1);
                                }),
                            ),
                        ))
                    }
                }
                range = range.child(line);
            }
            body = body.child(range);
        }
        if review {
            let warning=match state.tool {
                Tool::Duplicates=>self.t("仅将下列副本移到废纸篓。每组保留的文件列在副本下方。","Only the listed copies will go to Trash. The file kept is shown beneath each copy."),
                _ if state.replacements()>0 =>format!("{} {}",self.t("以下替换不能撤销。替换数量：","Replacements cannot be undone. Files to replace:"),state.replacements()),
                _=>self.t("只复制以下新增项，目标目录的其他文件保持不变。","Only these new items will be copied. Other destination files stay unchanged."),
            };
            body = body.child(
                row()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .text_color(color(if self.folder_destructive() {
                                ColorRole::ERROR
                            } else {
                                ColorRole::PRIMARY
                            }))
                            .child(warning),
                    )
                    .child(probe(
                        "folders-back",
                        button("folders-back", self.t("修改选择", "Edit selection"), false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let b = &mut this.ai_settings.folders;
                                b.clear_review();
                                b.offset = 0;
                                b.detail = None;
                                cx.notify();
                            })),
                    )),
            );
        } else if self.dialog_busy {
            body = body.child(muted().child(self.t(
                "正在本机检查文件，取消即可停止。",
                "Checking files locally. Cancel to stop.",
            )));
        } else if let Some(report) = &state.report {
            let summary = if state.tool == Tool::Compare {
                let count = |kind| report.rows().iter().filter(|r| r.kind == kind).count();
                format!(
                    "{} {}  ·  {} {}  ·  {} {}  ·  {} {}  ·  {} {}",
                    self.t("新增", "New"),
                    count(Difference::Missing),
                    self.t("替换", "Replace"),
                    count(Difference::Changed),
                    self.t("目标独有", "Only at target"),
                    count(Difference::TargetOnly),
                    self.t("相同", "Identical"),
                    report.identical,
                    self.t("已跳过", "Skipped"),
                    report.skipped
                )
            } else {
                format!(
                    "{} {}  ·  {} {}  ·  {} {}",
                    self.t("扫描", "Scanned"),
                    report.scanned,
                    if state.tool == Tool::Search {
                        self.t("匹配", "Matches")
                    } else {
                        self.t("副本", "Copies")
                    },
                    report.rows().len(),
                    self.t("已跳过", "Skipped"),
                    report.skipped
                )
            };
            let mut line = row().flex_wrap().child(muted().child(summary));
            if state.tool != Tool::Search {
                let missing = report
                    .rows()
                    .iter()
                    .enumerate()
                    .filter_map(|(i, r)| (r.kind == Difference::Missing).then_some(i))
                    .collect::<BTreeSet<_>>();
                if !missing.is_empty() {
                    line = line.child(probe(
                        "folders-all-new",
                        button(
                            "folders-all-new",
                            self.t("仅选新增", "Select new only"),
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.ai_settings.folders.selected = missing.clone();
                            cx.notify();
                        })),
                    ));
                }
                line = line.child(probe(
                    "folders-reset",
                    button("folders-reset", self.t("重新扫描", "Rescan"), false).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.reset_folder_results(cx);
                            this.submit_folders(window, cx);
                        }),
                    ),
                ));
            }
            body = body.child(line);
            if report.limited {
                body = body.child(muted().text_color(color(ColorRole::ERROR)).child(self.t(
                    "已达扫描上限，结果不完整。请缩小范围。",
                    "Scan limit reached. Results are partial; choose a smaller folder.",
                )));
            }
        } else if !scope.roots.is_empty() {
            let hint=match state.tool {
                Tool::Compare=>self.t("逐字节对比同名文件。仅做单向复制，不删除目标独有项。","Compare matching files byte for byte. One-way copy keeps destination-only items."),
                Tool::Duplicates=>self.t("逐字节核对非空文件，不重复计算硬链接。每组可更换保留件。","Compare non-empty files byte for byte. Hard links count once. Choose a file to keep in each group."),
                Tool::Search=>self.t("递归查找普通文件。点结果右侧的文件夹，在新标签中定位。","Search subfolders. Use the folder icon to locate a match in a new tab."),
            };
            body = body.child(muted().child(hint));
        }
        if !review && scope.hidden {
            body = body.child(muted().child(self.t("包含隐藏文件", "Includes hidden files")));
        }
        if let Some(report) = &state.report {
            body = body.child(self.folder_results(report, cx));
        }
        if state.tool == Tool::Search && !self.dialog_busy {
            body = body.child(self.smart_folders(scope, cx));
        }
        body.into_any_element()
    }

    fn smart_folders(&self, scope: SmartFolder, cx: &Context<Self>) -> AnyElement {
        let saved = smart_folders::saved(&self.settings);
        let enabled = scope.valid() && !saved.contains(&scope) && self.can_submit_folders(cx);
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.t("智能文件夹", "Smart folders")),
                    )
                    .child(probe(
                        "folders-save",
                        button("folders-save", self.t("保存搜索", "Save search"), false)
                            .disabled(!enabled)
                            .on_click(cx.listener(|this, _, _, cx| this.save_smart_folder(cx))),
                    )),
            )
            .children(saved.into_iter().enumerate().map(|(i, saved)| {
                let open = saved.clone();
                let removing = self.ai_settings.folders.removing.as_ref() == Some(&saved);
                let id = ("folders-load", i);
                let remove = ("folders-remove", i);
                let caption = format!(
                    "{} · {}",
                    saved.query,
                    saved
                        .roots
                        .iter()
                        .map(|p| leaf(p))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                row()
                    .child(div().flex_1().min_w_0().overflow_hidden().child(probe(
                        id,
                        button(id, caption, false).on_click(cx.listener(move |this, _, w, cx| {
                            this.reset_folder_results(cx);
                            this.ai_settings.folders.area = Area::Saved;
                            this.ai_settings.folders.saved = Some(open.clone());
                            this.form["smart-query"]
                                .update(cx, |input, cx| input.set_value(open.query.clone(), w, cx));
                        })),
                    )))
                    .child(probe(
                        remove,
                        button(
                            remove,
                            if removing {
                                self.t("确认移除", "Confirm")
                            } else {
                                self.t("移除", "Remove")
                            },
                            false,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.remove_smart_folder(&saved, cx)),
                        ),
                    ))
            }))
            .into_any_element()
    }

    fn folder_results(&self, report: &Report, cx: &Context<Self>) -> AnyElement {
        let state = &self.ai_settings.folders;
        let review = state.plan.is_some();
        let count = if review {
            state.selected.len()
        } else {
            report.rows().len()
        };
        let indices = if review {
            state
                .selected
                .iter()
                .copied()
                .skip(state.offset)
                .take(PAGE)
                .collect::<Vec<_>>()
        } else {
            (state.offset..(state.offset + PAGE).min(count)).collect()
        };
        let page = state.offset / PAGE + 1;
        let mut list = div().flex().flex_col().gap_1();
        if count > PAGE {
            let controls = |next: bool| {
                let id = if next {
                    "folders-forward"
                } else {
                    "folders-prev"
                };
                let (symbol, label) = if next {
                    ("chevron_right", self.t("下一页", "Next page"))
                } else {
                    ("chevron_left", self.t("上一页", "Previous page"))
                };
                probe(
                    id,
                    IconButton::new(id, icon(symbol), label)
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(if next {
                            state.offset + PAGE >= count
                        } else {
                            state.offset == 0
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let b = &mut this.ai_settings.folders;
                            b.offset = if next {
                                b.offset + PAGE
                            } else {
                                b.offset.saturating_sub(PAGE)
                            };
                            b.detail = None;
                            cx.notify();
                        })),
                )
            };
            list = list.child(
                row()
                    .justify_end()
                    .child(controls(false))
                    .child(muted().child(format!("{page} / {}", count.div_ceil(PAGE))))
                    .child(controls(true)),
            );
        }
        for i in indices {
            let entry = &report.rows()[i];
            let label = match entry.kind {
                Difference::Match => self.t("匹配", "Match"),
                Difference::Missing => self.t("新增", "New"),
                Difference::Changed => self.t("替换", "Replace"),
                Difference::TargetOnly => self.t("目标独有", "Only at target"),
                Difference::Blocked => self.t("已跳过", "Skipped"),
                Difference::Duplicate => self.t("副本", "Copy"),
            };
            let path = entry.path.clone();
            let mut line = row().h(px(36.)).when(entry.selectable() && !review, |d| {
                let id = ("folders-check", i);
                d.child(probe(
                    id,
                    MaterialCheckbox::new(id, path.display().to_string())
                        .show_label(false)
                        .checked(state.selected.contains(&i))
                        .disabled(self.dialog_busy)
                        .on_change(cx.listener(move |this, s, _, cx| {
                            let selected = &mut this.ai_settings.folders.selected;
                            if *s == CheckboxState::Checked {
                                selected.insert(i);
                            } else {
                                selected.remove(&i);
                            }
                            cx.notify();
                        })),
                ))
            });
            let danger = matches!(entry.kind, Difference::Changed | Difference::Duplicate);
            let full = path.display().to_string();
            let detail = ("folders-detail", i);
            let mut title = relative_label(&path, report.roots());
            if entry.is_directory() {
                title.push('/');
                if entry.enclosed > 0 {
                    title.push_str(&format!(" (+{})", entry.enclosed));
                }
            }
            line = line
                .child(
                    div()
                        .text_color(color(if danger {
                            ColorRole::ERROR
                        } else {
                            ColorRole::PRIMARY
                        }))
                        .text_size(px(12.))
                        .child(label),
                )
                .child(probe(
                    detail,
                    div()
                        .id(detail)
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .cursor_pointer()
                        .child(path_line(title))
                        .tooltip(move |w, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(full.clone()).build(w, cx)
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let v = &mut this.ai_settings.folders.detail;
                            *v = (*v != Some(i)).then_some(i);
                            cx.notify();
                        })),
                ))
                .when(
                    entry.kind != Difference::Blocked
                        && (!entry.is_directory() || entry.kind == Difference::Missing),
                    |d| d.child(muted().child(format_size(Some(entry.bytes)))),
                );
            if !review {
                let id = ("folders-reveal", i);
                line =
                    line.child(probe(
                        id,
                        IconButton::new(
                            id,
                            icon("folder_open"),
                            self.t("在目录中显示", "Show in folder"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .disabled(self.dialog_busy)
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.reveal_scan_item(path.clone(), w, cx)
                        })),
                    ));
            }
            list = list.child(line);
            let expanded = state.detail == Some(i);
            if expanded {
                list = list.child(muted().child(entry.path.display().to_string()));
            }
            if (expanded || review || state.tool == Tool::Duplicates)
                && let Some(other) = entry.counterpart()
            {
                let duplicate = entry.kind == Difference::Duplicate;
                let label = if duplicate {
                    self.t("保留", "Keep")
                } else {
                    self.t("目标", "To")
                };
                let caption = if expanded {
                    other.display().to_string()
                } else {
                    relative_label(other, report.roots())
                };
                let id = ("folders-keep", i);
                let full = other.display().to_string();
                let mut peer = row().child(muted().child(label)).child(
                    muted()
                        .id(("folders-peer", i))
                        .flex_1()
                        .min_w_0()
                        .when(!expanded, |d| d.truncate())
                        .child(caption)
                        .tooltip(move |w, cx| {
                            gpui_kit::component::tooltip::Tooltip::new(full.clone()).build(w, cx)
                        }),
                );
                if duplicate && !review {
                    peer = peer.child(probe(
                        id,
                        button(id, self.t("改留上方文件", "Keep upper file"), false)
                            .disabled(self.dialog_busy)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let b = &mut this.ai_settings.folders;
                                if let Some(report) = b.report.as_mut().and_then(Arc::get_mut)
                                    && report.keep_duplicate(i).is_ok()
                                {
                                    b.selected.remove(&i);
                                    b.detail = None;
                                    cx.notify();
                                }
                            })),
                    ));
                }
                list = list.child(peer);
            }
        }
        list.into_any_element()
    }
}
