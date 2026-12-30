use super::*;
use aether_core::{CancelToken, DirectoryEvent, FileEntry, ObjectIdentity, RequestKey};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
mod model;
pub(super) use model::NavigationTree;

struct TreeRow {
    path: PathBuf,
    label: String,
    depth: usize,
    identity: Option<ObjectIdentity>,
    expandable: bool,
    notice: bool,
}

fn children(
    path: &Path,
    hidden: bool,
    expected: Option<&ObjectIdentity>,
    cancel: &CancelToken,
) -> aether_core::Result<Vec<FileEntry>> {
    let identity = ObjectIdentity::read(path)?;
    if expected.is_some_and(|old| !old.same_object(&identity)) {
        return Err(aether_core::AppError::internal(
            "Directory changed. Reopen to refresh.",
        ));
    }
    let mut directories = Vec::new();
    aether_core::fs::scan_local_directory(
        path,
        hidden,
        RequestKey {
            tab_id: 0,
            pane_id: 0,
            generation: 0,
        },
        cancel,
        |event| {
            if let DirectoryEvent::Batch { entries, .. } = event {
                directories.extend(entries.into_iter().filter(|entry| entry.is_dir));
            }
            true
        },
    )?;
    if !identity.same_object(&ObjectIdentity::read(path)?) {
        return Err(aether_core::AppError::internal(
            "Directory changed. Reopen to refresh.",
        ));
    }
    directories.sort_by_cached_key(|entry| entry.display_name.to_lowercase());
    Ok(directories)
}

impl Explorer {
    pub(crate) fn prepare_navigation_tree(&mut self, cx: &mut Context<Self>) {
        let root = self
            .local_directory()
            .or_else(|| self.sidebar.tree.root.clone())
            .unwrap_or_else(|| self.paths.home.clone());
        if self
            .sidebar
            .tree
            .root
            .as_ref()
            .is_none_or(|old| !root.starts_with(old))
        {
            if let Some(old) = self.sidebar.tree.root.replace(root.clone())
                && old != self.paths.home
            {
                self.sidebar.tree.collapse(&old);
            }
            self.read_navigation_branch(root, None, cx);
        }
    }

    fn read_navigation_branch(
        &mut self,
        path: PathBuf,
        identity: Option<ObjectIdentity>,
        cx: &mut Context<Self>,
    ) {
        let (generation, cancel) = self.sidebar.tree.begin(path.clone());
        let folder = path.clone();
        let hidden = self.settings.bool("showHiddenFiles");
        self.job(
            move || children(&folder, hidden, identity.as_ref(), &cancel).map_err(Into::into),
            move |this, result, _| this.sidebar.tree.finish(&path, generation, result),
            cx,
        );
    }
    pub(crate) fn refresh_navigation_tree(&mut self, cx: &mut Context<Self>) {
        let root = self.sidebar.tree.root.clone();
        let home_open = self.sidebar.tree.branches.contains_key(&self.paths.home);
        self.sidebar.tree.branches.clear();
        if let Some(root) = root {
            self.read_navigation_branch(root, None, cx);
        }
        if home_open && self.sidebar.tree.root.as_ref() != Some(&self.paths.home) {
            self.read_navigation_branch(self.paths.home.clone(), None, cx);
        }
    }

    fn toggle_navigation_branch(
        &mut self,
        path: PathBuf,
        identity: Option<ObjectIdentity>,
        cx: &mut Context<Self>,
    ) {
        if self.sidebar.tree.branches.contains_key(&path) {
            self.sidebar.tree.collapse(&path);
        } else {
            self.read_navigation_branch(path, identity, cx);
        }
        cx.notify();
    }

    fn navigation_tree_rows(&self) -> Vec<TreeRow> {
        fn append(tree: &NavigationTree, row: TreeRow, output: &mut Vec<TreeRow>) {
            let depth = row.depth + 1;
            let branch = tree.branches.get(&row.path);
            let path = row.path.clone();
            output.push(row);
            if let Some(branch) = branch {
                for entry in &branch.entries {
                    append(
                        tree,
                        TreeRow {
                            path: entry.path.clone(),
                            label: entry.display_name.clone(),
                            identity: entry.identity.clone(),
                            depth,
                            expandable: !entry.is_symlink && entry.capabilities.read_children,
                            notice: false,
                        },
                        output,
                    );
                }
                if branch.loading || branch.error.is_some() || branch.entries.is_empty() {
                    output.push(TreeRow {
                        path,
                        label: String::new(),
                        depth,
                        identity: None,
                        expandable: false,
                        notice: true,
                    });
                }
            }
        }
        let mut rows = Vec::new();
        let mut roots = vec![(self.paths.home.clone(), self.t("个人目录", "Home"))];
        if let Some(root) = &self.sidebar.tree.root
            && root != &self.paths.home
        {
            roots.push((
                root.clone(),
                crate::state::location_title(&Location::Local(root.clone())),
            ));
        }
        for (path, label) in roots {
            append(
                &self.sidebar.tree,
                TreeRow {
                    path,
                    label,
                    depth: 0,
                    identity: None,
                    expandable: true,
                    notice: false,
                },
                &mut rows,
            );
        }
        rows
    }

    pub(crate) fn render_navigation_tree(&self, cx: &mut Context<Self>) -> AnyElement {
        self.render_navigation_tree_template(None, cx)
    }
    pub(crate) fn render_navigation_tree_template(
        &self,
        template: Option<aether_core::skin_plugins::templates::Node>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = Arc::new(self.navigation_tree_rows());
        let count = rows.len();
        let weak = cx.entity().downgrade();
        let tokens = self.navigation_tokens();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .px_2()
            .pt_2()
            .child(
                div()
                    .h(px(38.))
                    .flex_shrink_0()
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(theme::text_size(12.))
                    .text_color(tokens.secondary)
                    .child(self.t("目录树", "Folders"))
                    .child(
                        IconButton::new(
                            "navigation-tree-refresh",
                            icon("refresh").color(tokens.secondary),
                            self.t("刷新目录树", "Refresh folders"),
                        )
                        .button_size(ButtonSize::ExtraSmall)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.refresh_navigation_tree(cx);
                            cx.notify();
                        })),
                    ),
            )
            .child(
                uniform_list("navigation-tree", count, move |range, _, cx| {
                    weak.update(cx, |this, cx| {
                        range
                            .map(|index| {
                                this.navigation_tree_row(&rows[index], template.as_ref(), cx)
                            })
                            .collect()
                    })
                    .unwrap_or_default()
                })
                .flex_1()
                .min_h_0()
                .track_scroll(&self.sidebar.tree_scroll),
            )
            .into_any_element()
    }

    fn navigation_tree_row(
        &self,
        row: &TreeRow,
        template: Option<&aether_core::skin_plugins::templates::Node>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tokens = self.navigation_tokens();
        let path = row.path.clone();
        let key = Location::Local(path.clone()).stable_key();
        let indent = (row.depth as f32 * 16.).min(80.);
        if row.notice {
            let branch = &self.sidebar.tree.branches[&path];
            let label = if branch.loading {
                self.t("正在读取…", "Loading…")
            } else if branch.error.is_some() {
                self.t("读取失败 · 点击重试", "Could not load · Retry")
            } else {
                self.t("没有子文件夹", "No subfolders")
            };
            return MaterialButton::new(format!("navigation-tree-notice:{key}"))
                .variant(ButtonVariant::Text)
                .button_size(ButtonSize::ExtraSmall)
                .disabled(branch.error.is_none())
                .h(px(36.))
                .w_full()
                .justify_start()
                .pl(px(indent + 28.))
                .text_size(theme::text_size(11.))
                .text_color(tokens.secondary)
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.read_navigation_branch(path.clone(), None, cx)
                }))
                .into_any_element();
        }
        let expanded = self.sidebar.tree.branches.contains_key(&path);
        let selected = self.page == Page::Files && self.local_directory().as_ref() == Some(&path);
        let target = path.clone();
        let folder = path.clone();
        let identity = row.identity.clone();
        let disclosure = format!("navigation-tree-toggle:{key}");
        let fields = template.map(|template| {
            self.navigation_template(
                &format!("tree-{key}"),
                &row.label,
                selected,
                icon(if expanded { "folder_open" } else { "folder" })
                    .size(px(18.))
                    .color(tokens.secondary)
                    .into_any_element(),
                template,
            )
        });
        div()
            .h(px(36.))
            .w_full()
            .pl(px(indent))
            .flex()
            .items_center()
            .rounded(px(9.))
            .when(selected, |d| d.bg(tokens.inset))
            .child(
                IconButton::new(
                    disclosure.clone(),
                    icon(if expanded {
                        "expand_more"
                    } else {
                        "chevron_right"
                    })
                    .color(tokens.secondary),
                    format!(
                        "{} {}",
                        self.t(
                            if expanded { "收起" } else { "展开" },
                            if expanded { "Collapse" } else { "Expand" }
                        ),
                        row.label
                    ),
                )
                .button_size(ButtonSize::ExtraSmall)
                .w(px(24.))
                .min_w_0()
                .disabled(!row.expandable)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.toggle_navigation_branch(folder.clone(), identity.clone(), cx)
                }))
                .map(|d| crate::ui_test::probe(disclosure, d)),
            )
            .child(
                MaterialButton::new(format!("navigation-tree-open:{key}"))
                    .variant(ButtonVariant::Text)
                    .button_size(ButtonSize::ExtraSmall)
                    .shape(ButtonShape::Square)
                    .flex_1()
                    .min_w_0()
                    .h(px(34.))
                    .px_1()
                    .justify_start()
                    .gap_2()
                    .text_color(tokens.text)
                    .when(template.is_none(), |d| {
                        d.icon(
                            icon(if expanded { "folder_open" } else { "folder" })
                                .size(px(18.))
                                .color(tokens.secondary),
                        )
                    })
                    .when(template.is_none(), |d| {
                        d.child(
                            div()
                                .truncate()
                                .text_size(theme::text_size(13.))
                                .child(row.label.clone()),
                        )
                    })
                    .children(fields)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.sidebar.drawer_open = false;
                        this.navigate(Location::Local(target.clone()), window, cx)
                    }))
                    .map(|d| crate::ui_test::probe(format!("navigation-tree-open:{key}"), d)),
            )
            .into_any_element()
    }

    pub(crate) fn render_sidebar_footer(&self, cx: &mut Context<Self>) -> AnyElement {
        let tokens = self.navigation_tokens();
        div()
            .mx_2()
            .py_2()
            .flex_shrink_0()
            .border_t_1()
            .border_color(tokens.divider)
            .flex()
            .items_center()
            .child(
                MaterialButton::new("settings")
                    .variant(ButtonVariant::Text)
                    .shape(ButtonShape::Square)
                    .flex_1()
                    .justify_start()
                    .text_color(tokens.text)
                    .icon(icon("tune").color(tokens.secondary))
                    .child(self.t("显示选项", "Display options"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.page = Page::Settings;
                        this.workspace_focus.focus(window, cx);
                        cx.notify();
                    }))
                    .map(|d| crate::ui_test::probe("settings", d)),
            )
            .child(
                IconButton::new(
                    "sidebar-history",
                    icon("history").color(tokens.secondary),
                    self.t("操作历史", "History"),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.activate_sidebar(&Destination::History, window, cx)
                }))
                .map(|d| crate::ui_test::probe("sidebar-history", d)),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn navigation_children_use_real_directories_and_respect_hidden_and_identity() {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["b", "A", ".hidden"] {
            std::fs::create_dir(tmp.path().join(name)).unwrap();
        }
        std::fs::write(tmp.path().join("file.txt"), "file").unwrap();
        let cancel = CancelToken::new();
        let entries = children(tmp.path(), false, None, &cancel).unwrap();
        assert_eq!(
            entries
                .iter()
                .map(|e| e.display_name.as_str())
                .collect::<Vec<_>>(),
            ["A", "b"]
        );
        assert_eq!(children(tmp.path(), true, None, &cancel).unwrap().len(), 3);
        let other = tempfile::tempdir().unwrap();
        assert!(
            children(
                tmp.path(),
                false,
                Some(&ObjectIdentity::read(other.path()).unwrap()),
                &cancel
            )
            .is_err()
        );
        cancel.cancel();
        assert!(children(tmp.path(), false, None, &cancel).is_err());
    }
}
