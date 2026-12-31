//! 针对源声明编辑；投影只回写覆盖值，共享组件只编辑一次。
use super::*;
use crate::views::glass::integration::MaterialFeedback;
use aether_core::skin_plugins::canvas::{ComponentStyle, Element, Material, Style};
use aether_core::skin_plugins::ui::{Node, Ui};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub(super) enum Change {
    Material(Material),
    Radius(u8),
    Background(&'static str),
    Inherit,
}

impl Change {
    fn apply(self, style: &mut ComponentStyle) {
        match self {
            Self::Material(v) => style.material = Some(v),
            Self::Radius(v) => style.radius = Some(v),
            Self::Background(v) => style.background = Some(v.into()),
            Self::Inherit => *style = ComponentStyle::default(),
        }
    }
}

fn inline(s: &Style) -> ComponentStyle {
    ComponentStyle {
        material: s.material,
        radius: s.radius,
        background: s.background.clone(),
    }
}

pub(super) struct Target {
    pub title: String,
    pub style: Style,
    pub can_clear: bool,
    // 只在预览时定位。编辑始终按源序号，不能按相同的类或样式广播。
    id: Option<String>,
    source: usize,
    projected: bool,
}

impl Target {
    pub fn kind(&self) -> Material {
        self.style.material.unwrap_or_default()
    }
    pub fn radius(&self) -> u8 {
        self.style
            .radius
            .unwrap_or(if self.kind() == Material::ControlGlass {
                20
            } else {
                0
            })
    }
    fn edit(&self, skin: &mut Skin, change: Change) {
        if let Some(ui) = &mut skin.ui {
            let mut index = 0;
            ui.visit_elements_mut(|_, e| {
                if index == self.source {
                    let mut values = inline(&e.style);
                    change.clone().apply(&mut values);
                    e.style.material = values.material;
                    e.style.radius = values.radius;
                    e.style.background = values.background;
                }
                index += 1;
            });
        } else if let Some(id) = &self.id {
            let values = skin.layout_styles.entry(id.clone()).or_default();
            change.apply(values);
            if *values == ComponentStyle::default() {
                skin.layout_styles.remove(id);
            }
        }
    }
}

fn targets(skin: &Skin) -> Vec<Target> {
    let mut targets = Vec::new();
    if let Some(ui) = &skin.ui {
        let mut copy = ui.clone();
        copy.visit_elements_mut(|scope, e| {
            let source = targets.len();
            let class = e.class.as_ref().and_then(|c| ui.styles.get(c));
            let mut style = class.cloned().unwrap_or_default();
            let values = inline(&e.style);
            values.apply(&mut style);
            style.opacity = e.style.opacity.or(style.opacity);
            if let Some(color) = &e.style.foreground {
                style.foreground = Some(color.clone());
            }
            if e.style.gradient.is_some() {
                style.gradient = e.style.gradient.clone();
            }
            let name = e.id.clone().or_else(|| e.label.clone()).unwrap_or_else(|| {
                format!(
                    "{} #{}",
                    e.class.clone().unwrap_or_else(|| format!("{:?}", e.layout)),
                    source + 1
                )
            });
            let title = if scope == "wide" && ui.compact.is_none() {
                name
            } else {
                format!("{scope} · {name}")
            };
            let can_clear = values != ComponentStyle::default()
                && !(style.gradient.is_some()
                    && class.and_then(|c| c.material).unwrap_or_default() != Material::Solid);
            targets.push(Target {
                title,
                source,
                projected: false,
                id: e.id.clone(),
                style,
                can_clear,
            });
        });
    } else {
        for (id, mut style) in skin.layout_elements() {
            let values = skin.layout_styles.get(&id);
            if let Some(values) = values {
                values.apply(&mut style);
            }
            targets.push(Target {
                title: id.clone(),
                id: Some(id),
                source: targets.len(),
                projected: true,
                style,
                can_clear: values.is_some(),
            });
        }
    }
    targets
}

pub(super) struct Editor {
    pub index: usize,
    pub list: Vec<Target>,
    pub feedback: Rc<MaterialFeedback>,
}

impl Editor {
    pub fn new(skin: &Skin) -> Self {
        let mut editor = Self {
            index: 0,
            list: Vec::new(),
            feedback: Default::default(),
        };
        editor.refresh(skin, true);
        editor
    }
    pub fn refresh(&mut self, skin: &Skin, reset: bool) {
        self.list = targets(skin);
        let index = if reset {
            self.list
                .iter()
                .position(|t| t.kind() != Material::Solid)
                .unwrap_or_default()
        } else {
            self.index.min(self.list.len().saturating_sub(1))
        };
        self.select(index);
    }
    pub fn select(&mut self, index: usize) {
        self.index = index;
        self.feedback = Default::default();
    }
}

// 按源声明顺序在当前投影中定位。引用只用于这一帧，不向皮肤写入选中标记。
// 共享组件的每个 use 都引用同一声明，宽窄版同名节点和相同的匿名容器则要区分。
fn locate<'a>(ui: &'a Ui, target: &Target, legacy: bool) -> Option<&'a Element> {
    fn visit<'a>(n: &'a Node, left: &mut usize, id: Option<&str>) -> Option<&'a Element> {
        let children = match n {
            Node::Element(e) => {
                if let Some(id) = id {
                    if e.id.as_deref() == Some(id) {
                        return Some(e);
                    }
                } else if *left == 0 {
                    return Some(e);
                } else {
                    *left -= 1;
                }
                &e.children
            }
            Node::Row(g) | Node::Column(g) => &g.children,
            Node::Switch { yes, no, .. } => {
                return visit(yes, left, id).or_else(|| visit(no.as_deref()?, left, id));
            }
            _ => return None,
        };
        children.iter().find_map(|n| visit(n, left, id))
    }
    let id = if target.projected {
        target.id.as_deref()
    } else {
        None
    };
    let mut left = target.source;
    for tree in std::iter::once(&ui.wide).chain(ui.compact.iter().map(|c| &c.layout)) {
        if legacy {
            // 旧树投影后，宿主生成的外框和标题不计入作者的声明序号。
            let Node::Element(root) = &tree.body else {
                return None;
            };
            let Node::Element(header) = root.children.first()? else {
                return None;
            };
            for node in header
                .children
                .iter()
                .filter(|n| matches!(n, Node::Row(_)))
                .chain(root.children.get(1))
            {
                if let Some(found) = visit(node, &mut left, id) {
                    return Some(found);
                }
            }
        } else {
            for node in tree
                .header
                .iter()
                .flat_map(|h| h.children.iter())
                .chain(std::iter::once(&tree.body))
            {
                if let Some(found) = visit(node, &mut left, id) {
                    return Some(found);
                }
            }
        }
    }
    ui.components.values().find_map(|n| visit(n, &mut left, id))
}

impl Explorer {
    pub(super) fn studio_edit_style(&mut self, change: Change, cx: &mut Context<Self>) {
        self.studio_change(
            |d| {
                let Some(t) = d.editor.list.get(d.editor.index) else {
                    return;
                };
                let mut skin = d.current.skin.clone();
                t.edit(&mut skin, change);
                d.edit(|design| design.skin = skin);
            },
            cx,
        );
    }
    pub(in crate::views) fn studio_selection<'a>(
        &self,
        ui: &'a Ui,
    ) -> Option<(&'a Element, Rc<MaterialFeedback>)> {
        let Session::Studio(d) = &self.skin_trial.as_ref()?.session else {
            return None;
        };
        if d.section != Section::Component {
            return None;
        }
        let target = d.editor.list.get(d.editor.index)?;
        let legacy = d.current.skin.ui.as_ref().is_some_and(|u| !u.canvas);
        Some((locate(ui, target, legacy)?, d.editor.feedback.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn anonymous_and_reused_declarations_are_distinct() {
        let mut skin = default_package().contributes.skin.clone();
        let ui = skin.ui.as_mut().unwrap();
        ui.compact = Some(aether_core::skin_plugins::ui::Compact {
            below: 980,
            layout: ui.wide.clone(),
        });
        let list = targets(&skin);
        let ui = skin.ui.as_ref().unwrap();
        let a = locate(ui, &list[0], false).unwrap();
        let b = locate(ui, &list[list.len() / 2], false).unwrap();
        assert_eq!(a, b);
        assert!(!std::ptr::eq(a, b));
    }

    #[::core::prelude::v1::test]
    fn projected_and_shared_edits_roundtrip_without_freezing_layout_or_changing_classes() {
        let mut skin =
            SkinPackage::parse(include_bytes!("../../../../../../plugins/skins/mulan.json"))
                .unwrap()
                .contributes
                .skin;
        let original = skin.clone();
        let editor = Editor::new(&skin);
        let side = &editor.list[editor.index];
        assert_eq!(side.title, "skin-sidebar");
        side.edit(&mut skin, Change::Radius(24));
        assert!(skin.ui.is_none());
        assert_eq!(skin.layout_styles["skin-sidebar"].radius, Some(24));
        assert_eq!(
            skin.layout_styles["skin-sidebar"].material,
            Some(Material::Glass)
        );
        skin.validate().unwrap();
        side.edit(&mut skin, Change::Inherit);
        assert!(!skin.layout_styles.contains_key("skin-sidebar"));
        assert_eq!(skin.layout, original.layout);

        let mut skin = SkinPackage::parse(include_bytes!(
            "../../../../../../examples/skins/lagoon.json"
        ))
        .unwrap()
        .contributes
        .skin;
        let orig = skin.clone();
        let list = targets(&skin);
        let tools = list
            .iter()
            .find(|t| t.title.starts_with("@browser") && t.kind() == Material::ControlGlass)
            .unwrap();
        tools.edit(&mut skin, Change::Material(Material::Solid));
        tools.edit(&mut skin, Change::Background("$selected"));
        skin.validate().unwrap();
        let next = targets(&skin);
        assert_eq!(next[tools.source].kind(), Material::Solid);
        assert_eq!(
            next[tools.source].style.background.as_deref(),
            Some("$selected")
        );
        assert_eq!(
            next.iter()
                .filter(|t| t.kind() == Material::ControlGlass)
                .count()
                + 1,
            list.iter()
                .filter(|t| t.kind() == Material::ControlGlass)
                .count()
        );
        tools.edit(&mut skin, Change::Inherit);
        assert_eq!(skin, orig);
    }
}
