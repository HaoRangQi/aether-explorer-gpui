//! 发现页只投影当前可用的资源。浏览不会安装、授权或改动工作区。
use super::*;
use aether_core::{
    icon_plugins::{self, IconRegistry},
    plugins::PluginSource,
    skin_plugins::{MAX_BYTES, SkinPackage, SkinRegistry},
};
use std::{collections::BTreeSet, fs::File, io::Read, sync::Arc};

pub(super) struct OptionalSkin {
    package: SkinPackage,
    bytes: Arc<[u8]>,
}

pub(super) fn optional_skin() -> Option<OptionalSkin> {
    let root = runtime::bundled_directory()?;
    let mut path = root.join("Discover/finder-classic.json");
    if cfg!(debug_assertions)
        && root == std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/code")
    {
        path = root.join("../../examples/skins/finder-classic.json");
    }
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    let package = SkinPackage::parse(&bytes).ok()?;
    (package.id == "indie.finder-classic").then(|| OptionalSkin {
        package,
        bytes: bytes.into(),
    })
}

const PHOTO: [&str; 3] = [
    "example.image-info",
    "example.file-compare",
    "example.selection-report",
];
const DATA: [&str; 3] = [
    "example.data-preview",
    "example.text-analysis",
    "example.archive-preview",
];

fn title(text: String) -> Div {
    div()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}
fn caption(text: String) -> Div {
    div()
        .min_w_0()
        .whitespace_normal()
        .text_size(px(13.))
        .text_color(color(ColorRole::ON_SURFACE_VARIANT))
        .child(text)
}
fn tile() -> Div {
    div()
        .flex_basis(px(254.))
        .flex_grow(1.)
        .min_w_0()
        .rounded(px(14.))
        .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
        .p_3()
        .flex()
        .flex_col()
        .gap_2()
}
fn preview(view: impl IntoElement) -> Div {
    div()
        .h(px(78.))
        .flex()
        .items_center()
        .justify_center()
        .child(view)
}

impl Explorer {
    fn discovery_label(&self, active: bool, enabled: Option<bool>) -> String {
        match (active, enabled) {
            (true, _) => self.t("使用中", "In use"),
            (_, None) => self.t("安装并使用", "Install & apply"),
            (_, Some(false)) => self.t("启用并使用", "Enable & apply"),
            (_, Some(true)) => self.t("使用", "Apply"),
        }
    }

    pub(super) fn render_plugin_discovery(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.plugin_workbench.busy
            || self.settings_edit_in_progress()
            || self.skin_trial.is_some();
        let mut picks = div().flex().flex_wrap().gap_3();
        if let Some(item) = &self.plugin_workbench.optional_skin {
            let registry = SkinRegistry::from_settings(&self.settings);
            let id = item.package.id.clone();
            let installed = registry.packages.iter().find(|p| p.package.id == id);
            // 同 ID 的本地改版保留原样，缩略图和版本也必须对应实际将应用的包。
            let skin = installed.map(|p| &p.package).unwrap_or(&item.package);
            let bytes = item.bytes.clone();
            let active = registry.current().id == id;
            let label = self.discovery_label(active, installed.map(|p| p.enabled));
            picks = picks.child(
                tile()
                    .child(preview(super::skins::preview(
                        skin,
                        self.dark,
                        &self.settings,
                    )))
                    .child(title(skin.name.clone()))
                    .child(caption(format!(
                        "{} · {}",
                        self.t("界面皮肤", "Skins"),
                        skin.version
                    )))
                    .child(
                        MaterialButton::new("discover-skin")
                            .variant(ButtonVariant::Tonal)
                            .disabled(busy || active)
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_skins(
                                    |r| {
                                        if r.packages.iter().any(|p| p.package.id == id) {
                                            r.change(&id, Some(true))?;
                                        } else {
                                            r.install(&bytes)?;
                                        }
                                        r.select(&id)
                                    },
                                    cx,
                                )
                            }))
                            .map(|v| crate::ui_test::probe("discover-skin", v)),
                    ),
            );
        }
        let icons = IconRegistry::from_settings(&self.settings);
        for package in icon_plugins::bundled_packages() {
            let id = &package.id;
            let installed = icons.packages.iter().find(|p| p.package.id == *id);
            let conflict = installed.is_some_and(|p| !p.bundled);
            let active = icons.active.as_ref() == Some(id);
            let actual = installed
                .filter(|p| p.bundled)
                .map_or(package, |p| &p.package);
            let probe = format!("discover-icon:{id}");
            let sample = div().flex().items_center().gap_2().children(
                ["folder", "document", "image", "archive"]
                    .map(|role| crate::views::appearance::file_icons::preview(actual, role, 40.)),
            );
            let label = if conflict {
                self.t("本地插件占用此 ID", "ID in use by a local plugin")
            } else {
                self.discovery_label(active, installed.map(|p| p.enabled))
            };
            picks = picks.child(
                tile()
                    .child(preview(sample))
                    .child(title(self.icon_package_title_text(actual)))
                    .child(caption(format!(
                        "{} · {}",
                        self.t("文件图标", "File icons"),
                        actual.version
                    )))
                    .child(
                        MaterialButton::new(probe.clone())
                            .variant(ButtonVariant::Tonal)
                            .disabled(busy || active || conflict)
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.change_icon_plugins(
                                    |r| {
                                        if r.packages
                                            .iter()
                                            .any(|p| p.package.id == *id && p.bundled)
                                        {
                                            r.set_enabled(id, true)?;
                                        } else {
                                            r.install(package.clone(), true)?;
                                        }
                                        r.select(Some(id))
                                    },
                                    cx,
                                )
                            }))
                            .map(|v| crate::ui_test::probe(probe, v)),
                    ),
            );
        }
        div().min_w_0().flex().flex_col().gap_3()
            .child(title(self.t("皮肤与图标", "Skins & icons")))
            .child(picks)
            .child(title(self.t("按任务安装", "Install by task")))
            .child(self.discovery_group("photo",self.t("影像交付", "Photo delivery"),PHOTO,cx))
            .child(self.discovery_group("data",self.t("数据检查", "Data inspection"),DATA,cx))
            .child(caption(self.t("也可以从“安装插件”导入本地组合包（.aether-set）。确认前可查看每项权限。", "Import a local collection (.aether-set) with Install plugin. Review permissions before confirming.")))
            .into_any_element()
    }

    fn discovery_group(
        &self,
        key: &str,
        name: String,
        ids: [&'static str; 3],
        cx: &mut Context<Self>,
    ) -> Div {
        let w = &self.plugin_workbench;
        let mut missing = !self.services.plugins.helper_available();
        let mut conflict = false;
        let mut ready = 0;
        let mut names = Vec::new();
        for id in ids {
            if let Some(entry) = w.registry.installed.iter().find(|p| p.manifest.id == id) {
                conflict |= entry.source != PluginSource::Official;
                ready += usize::from(entry.enabled && entry.source == PluginSource::Official);
                names.push(if entry.source == PluginSource::Official {
                    entry.manifest.name.as_str()
                } else {
                    id
                });
            } else if let Some(p) = w.available.iter().find(|p| p.manifest.id == id) {
                names.push(&p.manifest.name);
            } else {
                missing = true;
                names.push(id);
            }
        }
        let label = if conflict {
            self.t("本地插件占用此 ID", "ID in use by a local plugin")
        } else if missing {
            self.t("安装资源不可用", "Resources unavailable")
        } else if ready == ids.len() {
            self.t("已启用", "Enabled")
        } else {
            self.t("审阅并启用…", "Review & enable…")
        };
        let probe = format!("discover-group:{key}");
        div()
            .min_w_0()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .py_1()
            .child(
                div()
                    .flex_grow(1.)
                    .flex_basis(px(240.))
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(format!("{name}   {ready}/{}", ids.len())),
                    )
                    .child(caption(names.join(" · "))),
            )
            .child(
                MaterialButton::new(probe.clone())
                    .variant(ButtonVariant::Tonal)
                    .disabled(
                        conflict
                            || missing
                            || ready == ids.len()
                            || w.busy
                            || self.settings_edit_in_progress(),
                    )
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let keys = ids
                            .into_iter()
                            .map(|id| PluginKey::official(PluginKind::Code, id))
                            .collect();
                        this.review_plugin_selection(true, keys, BTreeSet::new(), cx);
                    }))
                    .map(|v| crate::ui_test::probe(probe, v)),
            )
    }
}
