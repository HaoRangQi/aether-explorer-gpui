//! 只保存皮肤自己的布尔状态和滚动位置。业务状态始终读取 Explorer 的原 owner。
use super::*;
use aether_core::skin_plugins::{
    canvas::Event,
    ui::{Action, Condition, TreeLayout, Ui},
};
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub(crate) struct State {
    scope: String,
    definition: Option<Ui>,
    pub values: BTreeMap<String, bool>,
    pub scroll: HashMap<String, ScrollHandle>,
    pub graphics: HashMap<String, std::sync::Arc<Image>>,
    pub sizes: HashMap<String, f32>,
    pub focus: HashMap<String, FocusHandle>,
    pub file_template: Option<aether_core::skin_plugins::templates::Node>,
    pub task_watch: Option<Task<()>>,
    pub toolbar_width: std::rc::Rc<std::cell::Cell<Option<f32>>>,
    pub status_width: std::rc::Rc<std::cell::Cell<Option<f32>>>,
}
impl State {
    pub fn sync(&mut self, scope: &str, ui: &Ui) {
        if self.scope != scope || self.definition.as_ref() != Some(ui) {
            self.scope = scope.into();
            self.definition = Some(ui.clone());
            self.values = ui.state.clone();
            self.scroll.clear();
            self.graphics.clear();
            self.sizes.clear();
            self.focus.clear();
            self.task_watch = None;
            self.toolbar_width.set(None);
            self.status_width.set(None);
        }
    }
    pub fn change(&mut self, event: &Event) {
        match event {
            Event::Toggle { state } => {
                if let Some(v) = self.values.get_mut(state) {
                    *v = !*v;
                }
            }
            Event::Set { state, value } => {
                if let Some(v) = self.values.get_mut(state) {
                    *v = *value;
                }
            }
            Event::Command { .. } => {}
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Facts {
    pub selection: bool,
    pub files: bool,
    pub sidebar: bool,
    pub preview: bool,
    pub vertical: bool,
    pub loading: bool,
    pub searching: bool,
    pub drawer: bool,
    pub glass: bool,
}

pub(super) fn source<'a>(
    ui: &'a Ui,
    node: &'a Node,
    source: aether_core::skin_plugins::collections::Source,
    facts: Facts,
    values: &BTreeMap<String, bool>,
) -> Option<&'a aether_core::skin_plugins::collections::Repeat> {
    match find_active(
        ui,
        node,
        facts,
        values,
        &|n| matches!(n, Node::Repeat(r) if r.source == source),
    )? {
        Node::Repeat(repeat) => Some(repeat),
        _ => None,
    }
}

pub(super) fn tab_axis(
    ui: &Ui,
    tree: &TreeLayout,
    facts: Facts,
    values: &BTreeMap<String, bool>,
) -> Option<bool> {
    use aether_core::skin_plugins::collections::{Axis, Source};
    if ui.has_action(Action::TabLayout) {
        return None;
    }
    let tabs = |node: &Node| {
        matches!(node, Node::Repeat(r) if r.source == Source::Tabs)
            || matches!(
                node,
                Node::Slot {
                    name: Widget::Tabs | Widget::VerticalTabs
                }
            )
    };
    let node = active_control(ui, tree, facts, values, &tabs)?;
    Some(match node {
        Node::Repeat(r) => r.axis == Axis::Column,
        Node::Slot { name } => *name == Widget::VerticalTabs,
        _ => return None,
    })
}

pub(super) fn active_control<'a>(
    ui: &'a Ui,
    tree: &'a TreeLayout,
    facts: Facts,
    values: &BTreeMap<String, bool>,
    predicate: &impl Fn(&Node) -> bool,
) -> Option<&'a Node> {
    tree.header
        .as_ref()
        .filter(|group| facts.visible(group.when))
        .and_then(|group| {
            group
                .children
                .iter()
                .find_map(|node| find_active(ui, node, facts, values, predicate))
        })
        .or_else(|| find_active(ui, &tree.body, facts, values, predicate))
}

fn find_active<'a>(
    ui: &'a Ui,
    node: &'a Node,
    facts: Facts,
    values: &BTreeMap<String, bool>,
    predicate: &impl Fn(&Node) -> bool,
) -> Option<&'a Node> {
    match node {
        Node::Use { name } => find_active(ui, ui.components.get(name)?, facts, values, predicate),
        Node::Switch { when, yes, no } => find_active(
            ui,
            if facts.visible(*when) {
                yes
            } else {
                no.as_ref()?
            },
            facts,
            values,
            predicate,
        ),
        Node::Element(e) if e.when.as_ref().is_none_or(|k| values.get(k) == Some(&true)) => e
            .children
            .iter()
            .find_map(|n| find_active(ui, n, facts, values, predicate)),
        Node::Row(g) | Node::Column(g) if facts.visible(g.when) => g
            .children
            .iter()
            .find_map(|n| find_active(ui, n, facts, values, predicate)),
        _ if predicate(node) => Some(node),
        _ => None,
    }
}
impl Facts {
    pub fn visible(self, when: Condition) -> bool {
        match when {
            Condition::Always => true,
            Condition::Selection => self.selection,
            Condition::NoSelection => !self.selection,
            Condition::Files => self.files,
            Condition::NotFiles => !self.files,
            Condition::SidebarVisible => self.sidebar,
            Condition::PreviewVisible => self.preview,
            Condition::VerticalTabs => self.vertical,
            Condition::HorizontalTabs => !self.vertical,
            Condition::Loading => self.loading,
            Condition::Searching => self.searching,
            Condition::SidebarDrawer => self.drawer,
            Condition::Glass => self.glass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn fixed_tab_direction_follows_active_structure_not_user_preference() {
        let ui: Ui = serde_json::from_value(serde_json::json!({
            "canvas":true,
            "state":{"hidden":false},
            "components":{"tabs":{"type":"slot","name":"verticalTabs"}},
            "wide":{"body":{"type":"element","children":[
                {"type":"element","when":"hidden","children":[
                    {"type":"slot","name":"tabs"}
                ]},
                {"type":"switch","when":"files","yes":{"type":"use","name":"tabs"},
                 "no":{"type":"row","when":"selection","children":[
                     {"type":"slot","name":"tabs"}
                 ]}}
            ]}},
            "compact":{"below":1100,"layout":{
                "header":{"children":[{"type":"slot","name":"tabs"}]},
                "body":{"type":"element"}
            }}
        }))
        .unwrap();
        for vertical in [true, false] {
            let facts = Facts {
                files: true,
                vertical,
                ..Facts::default()
            };
            assert_eq!(
                tab_axis(&ui, ui.at_width(1400.), facts, &ui.state),
                Some(true)
            );
            assert_eq!(
                tab_axis(&ui, ui.at_width(900.), facts, &ui.state),
                Some(false)
            );
        }
        assert_eq!(tab_axis(&ui, &ui.wide, Facts::default(), &ui.state), None);
        let facts = Facts {
            selection: true,
            ..Facts::default()
        };
        assert_eq!(tab_axis(&ui, &ui.wide, facts, &ui.state), Some(false));
    }

    #[::core::prelude::v1::test]
    fn repeat_tabs_follow_their_axis_and_switchable_tabs_keep_user_direction() {
        let arc = aether_core::skin_plugins::SkinPackage::parse(include_bytes!(
            "../../../../../examples/skins/arc.json"
        ))
        .unwrap();
        let ui = arc.contributes.skin.ui.unwrap();
        assert_eq!(
            tab_axis(&ui, &ui.wide, Facts::default(), &ui.state),
            Some(true)
        );
        let original = aether_core::skin_plugins::SkinPackage::parse(include_bytes!(
            "../../../../../plugins/skins/default.json"
        ))
        .unwrap();
        let ui = original.contributes.skin.ui.unwrap();
        assert_eq!(tab_axis(&ui, &ui.wide, Facts::default(), &ui.state), None);
    }

    #[::core::prelude::v1::test]
    fn local_state_survives_frames_but_not_replacing_the_definition_or_package() {
        let ui: Ui = serde_json::from_value(serde_json::json!({
            "canvas":true,"state":{"drawer":false},"wide":{"body":{"type":"element"}}
        }))
        .unwrap();
        let mut state = State::default();
        state.sync("one", &ui);
        state.change(&Event::Toggle {
            state: "drawer".into(),
        });
        state.sync("one", &ui);
        assert!(state.values["drawer"]);
        state.change(&Event::Set {
            state: "unknown".into(),
            value: true,
        });
        assert_eq!(state.values.len(), 1);
        state.sync("two", &ui);
        assert!(!state.values["drawer"]);
    }
    #[::core::prelude::v1::test]
    fn conditions_are_read_only_facts() {
        let f = Facts {
            files: true,
            vertical: true,
            loading: true,
            ..Facts::default()
        };
        assert!(
            f.visible(Condition::Files)
                && f.visible(Condition::VerticalTabs)
                && f.visible(Condition::Loading)
        );
        assert!(
            !f.visible(Condition::NotFiles)
                && !f.visible(Condition::Selection)
                && !f.visible(Condition::HorizontalTabs)
        );
    }
}
