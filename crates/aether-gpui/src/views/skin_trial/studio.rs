//! 皮肤工作室只持有展示声明；安装之前不写入设置。撤销记录不包含文件与窗口状态。
use super::*;
use aether_core::skin_plugins::{MAX_PACKAGES, Skin, default_package};
use std::collections::VecDeque;
mod components;
mod controls;
mod design;
mod material;
use design::{Design, Measure};

#[derive(Clone, Copy, Eq, PartialEq, Default)]
enum Section {
    #[default]
    Structure,
    Geometry,
    Palette,
    Component,
}

pub(super) struct Draft {
    id: String,
    templates: Vec<SkinPackage>,
    current: Design,
    undo: VecDeque<Design>,
    redo: Vec<Design>,
    section: Section,
    measure: Measure,
    editor: components::Editor,
}

impl Draft {
    fn new(registry: &SkinRegistry) -> Self {
        let source = registry.current();
        let templates = std::iter::once(default_package().clone())
            .chain(
                registry
                    .packages
                    .iter()
                    .filter(|p| p.enabled)
                    .map(|p| p.package.clone()),
            )
            .collect();
        Self {
            id: format!("studio.{}", uuid::Uuid::new_v4().simple()),
            templates,
            current: Design {
                skin: source.contributes.skin.clone(),
                template: source.id.clone(),
                follow_theme: registry.follow_theme,
            },
            undo: VecDeque::new(),
            redo: Vec::new(),
            section: Section::default(),
            measure: Measure::default(),
            editor: components::Editor::new(&source.contributes.skin),
        }
    }
    fn edit(&mut self, change: impl FnOnce(&mut Design)) {
        let mut next = self.current.clone();
        change(&mut next);
        if next == self.current {
            return;
        }
        if self.undo.len() == 32 {
            self.undo.pop_front();
        }
        self.undo
            .push_back(std::mem::replace(&mut self.current, next));
        self.redo.clear();
    }
    fn history(&mut self, redo: bool) {
        if redo {
            if let Some(next) = self.redo.pop() {
                self.undo
                    .push_back(std::mem::replace(&mut self.current, next));
            }
        } else if let Some(last) = self.undo.pop_back() {
            self.redo.push(std::mem::replace(&mut self.current, last));
        }
    }
    fn bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        let mut source = default_package().clone();
        source.contributes.skin = self.current.skin.clone();
        let package = source
            .fork(self.id.clone(), name.trim().to_owned())
            .map_err(|e| e.detail)?;
        let pretty = serde_json::to_vec_pretty(&package).map_err(|e| e.to_string())?;
        if pretty.len() <= MAX_BYTES {
            Ok(pretty)
        } else {
            serde_json::to_vec(&package).map_err(|e| e.to_string())
        }
    }
    fn candidate(&self, mut registry: SkinRegistry, name: &str) -> Result<SkinRegistry, String> {
        if registry.packages.iter().any(|p| p.package.id == self.id) {
            return Err("This copy already exists".into());
        }
        registry.install(&self.bytes(name)?).map_err(|e| e.detail)?;
        registry.select(&self.id).map_err(|e| e.detail)?;
        registry.follow_theme = self.current.follow_theme;
        Ok(registry)
    }
}

impl Explorer {
    pub(in crate::views) fn start_skin_studio(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.skin_trial.is_some() || self.reconcile_settings_draft(cx) {
            return;
        }
        let registry = SkinRegistry::from_settings(&self.settings);
        if registry.packages.len() >= MAX_PACKAGES {
            self.error = Some(self.t(
                "已安装 16 款皮肤，请先移除一款再创建副本。",
                "Remove a skin before creating a copy (16 installed).",
            ));
            cx.notify();
            return;
        }
        let draft = Draft::new(&registry);
        let mut name = registry.current().name.clone();
        let suffix = self.t("副本", "Copy");
        while name.len() + suffix.len() + 1 > 100 && !name.is_empty() {
            name.pop();
        }
        let name = format!("{name} {suffix}");
        let candidate = match draft.candidate(registry, &name) {
            Ok(r) => r,
            Err(message) => {
                self.error = Some(message);
                cx.notify();
                return;
            }
        };
        self.form["skin-draft-name"].update(cx, |input, cx| input.set_value(name, window, cx));
        self.skin_trial = Some(SkinTrial {
            base: self.settings.values.get("skinPlugins").cloned(),
            candidate: Some(candidate),
            error: None,
            session: Session::Studio(Box::new(draft)),
        });
        self.page = if self.tab().home {
            Page::Home
        } else {
            Page::Files
        };
        self.focus.focus(window, cx);
        self.apply_theme(cx);
    }

    fn studio_change(&mut self, change: impl FnOnce(&mut Draft), cx: &mut Context<Self>) {
        let Some(trial) = self.skin_trial.as_mut() else {
            return;
        };
        let Session::Studio(draft) = &mut trial.session else {
            return;
        };
        let template = draft.current.template.clone();
        change(draft);
        draft
            .editor
            .refresh(&draft.current.skin, template != draft.current.template);
        // 名称只在提交时应用；编辑到一半不应打断结构与配色预览。
        match draft.candidate(SkinRegistry::from_settings(&self.settings), "Preview") {
            Ok(candidate) => {
                trial.candidate = Some(candidate);
                trial.error = None;
                self.apply_theme(cx);
            }
            Err(error) => {
                trial.error = Some(error);
                cx.notify();
            }
        }
    }
    fn studio_tab(&mut self, section: Section, measure: Option<Measure>, cx: &mut Context<Self>) {
        if let Some(SkinTrial {
            session: Session::Studio(draft),
            ..
        }) = self.skin_trial.as_mut()
        {
            draft.section = section;
            if let Some(measure) = measure {
                draft.measure = measure;
            }
            cx.notify();
        }
    }
    fn save_studio(&mut self, install: bool, cx: &mut Context<Self>) {
        if self.reconcile_settings_draft(cx) {
            return;
        }
        let name = self.input("skin-draft-name", cx);
        let Some(trial) = self.skin_trial.as_mut() else {
            return;
        };
        if trial.base.as_ref() != self.settings.values.get("skinPlugins") || trial.error.is_some() {
            return;
        }
        let Session::Studio(draft) = &trial.session else {
            return;
        };
        if install {
            match draft.candidate(SkinRegistry::from_settings(&self.settings), &name) {
                Ok(candidate) => {
                    trial.candidate = Some(candidate);
                    self.finish_skin_trial(true, cx);
                }
                Err(error) => {
                    self.error = Some(error);
                    cx.notify();
                }
            }
        } else {
            let bytes = match draft.bytes(&name) {
                Ok(b) => b,
                Err(error) => {
                    self.error = Some(error);
                    cx.notify();
                    return;
                }
            };
            let filename = format!("{}.skin.json", draft.id);
            self.export_new_package(&filename, bytes, cx);
        }
    }
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn studio_sample(&self, cx: &App) -> Option<Vec<u8>> {
        let Session::Studio(draft) = &self.skin_trial.as_ref()?.session else {
            return None;
        };
        draft.bytes(&self.input("skin-draft-name", cx)).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::{Draft, SkinPackage, SkinRegistry, default_package};
    #[test]
    fn fork_keeps_source_intact_revalidates_and_never_overwrites() {
        let mut r = SkinRegistry::default();
        let source = default_package()
            .fork("example.calm".into(), "Calm".into())
            .unwrap();
        r.install(&serde_json::to_vec(&source).unwrap()).unwrap();
        r.select(&source.id).unwrap();
        let mut draft = Draft::new(&r);
        let old = draft.current.clone();
        draft.edit(|d| d.skin.geometry.sidebar_width = 296);
        let edited = draft.current.clone();
        draft.history(false);
        assert_eq!(draft.current, old);
        draft.history(true);
        assert_eq!(draft.current, edited);
        assert!(draft.bytes(" ").is_err());
        let saved = draft.candidate(r.clone(), "My copy").unwrap();
        assert_ne!(saved.current().id, r.current().id);
        assert_eq!(saved.packages[0].package, source);
        assert_eq!(r.current(), &source);
        assert_eq!(
            saved.current(),
            &SkinPackage::parse(&draft.bytes("My copy").unwrap()).unwrap()
        );
        assert!(draft.candidate(saved, "Second copy").is_err());
        draft.edit(|d| d.skin.geometry.sidebar_width = 600);
        assert!(draft.bytes("Too wide").is_err());
        draft.history(false);
        draft.edit(|d| d.skin.geometry.row_radius = 4);
        assert!(draft.redo.is_empty());
    }
}
