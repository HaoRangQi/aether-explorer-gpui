use super::*;
use aether_core::skin_plugins::{
    MainSide, Shell,
    canvas::Layout,
    ui::{Node, Widget},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Design {
    pub skin: Skin,
    pub template: String,
    pub follow_theme: bool,
}
impl Design {
    pub fn frame(&mut self, package: &SkinPackage) {
        let source = &package.contributes.skin;
        self.template = package.id.clone();
        self.skin.layout = source.layout;
        self.skin.layout_styles = source.layout_styles.clone();
        self.skin.ui = source.ui.clone();
        self.skin.banner = source.banner.clone();
    }
    pub fn colors(&mut self, package: &SkinPackage) {
        let source = &package.contributes.skin;
        self.skin.light = source.light.clone();
        self.skin.dark = source.dark.clone();
        self.follow_theme = false;
    }
    pub fn mirror(&mut self) -> bool {
        if let Some(ui) = &mut self.skin.ui {
            let mut changed = mirror_sidebar(&mut ui.wide.body);
            if let Some(compact) = &mut ui.compact {
                changed |= mirror_sidebar(&mut compact.layout.body);
            }
            return changed;
        }
        if self.skin.layout.shell == Shell::Workset {
            self.skin.layout.main_side =
                Some(if self.skin.layout.main_side == Some(MainSide::Right) {
                    MainSide::Left
                } else {
                    MainSide::Right
                });
            return true;
        }
        false
    }
}

// 只交换同一行中的侧栏与文件区，保留窗口控件、标题栏拖动区、条件分支和组件内部顺序。
fn contains(node: &Node, widget: Widget) -> bool {
    match node {
        Node::Slot { name } => *name == widget,
        Node::Element(e) => e.children.iter().any(|n| contains(n, widget)),
        Node::Row(g) | Node::Column(g) => g.children.iter().any(|n| contains(n, widget)),
        Node::Switch { yes, no, .. } => {
            contains(yes, widget) || no.as_ref().is_some_and(|n| contains(n, widget))
        }
        _ => false,
    }
}
fn mirror_sidebar(node: &mut Node) -> bool {
    let (horizontal, children) = match node {
        Node::Row(g) => (true, &mut g.children),
        Node::Column(g) => (false, &mut g.children),
        Node::Element(e) => (e.layout == Layout::Row, &mut e.children),
        Node::Switch { yes, no, .. } => {
            return mirror_sidebar(yes) | no.as_deref_mut().is_some_and(mirror_sidebar);
        }
        _ => return false,
    };
    if horizontal
        && let Some(side) = children.iter().position(|n| contains(n, Widget::Sidebar))
        && let Some(files) = children.iter().position(|n| contains(n, Widget::Files))
        && side != files
        && !contains(&children[side], Widget::WindowControls)
        && !contains(&children[files], Widget::WindowControls)
    {
        children.swap(side, files);
        return true;
    }
    children.iter_mut().any(mirror_sidebar)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub(super) enum Measure {
    #[default]
    Rail,
    Height,
    Corners,
    Gap,
    Grid,
}
impl Measure {
    pub fn limits(self) -> (u16, u16, u16) {
        match self {
            Self::Rail => (196, 300, 8),
            Self::Height => (24, 160, 4),
            Self::Corners => (0, 32, 2),
            Self::Gap => (4, 20, 2),
            Self::Grid => (100, 600, 10),
        }
    }
    pub fn value(self, skin: &Skin, default_height: u16, default_grid: u16) -> u16 {
        let m = skin.views.as_ref().map(|v| v.metrics).unwrap_or_default();
        match self {
            Self::Rail => skin.geometry.sidebar_width,
            Self::Height => m.row_height.unwrap_or(default_height),
            Self::Corners => skin.geometry.row_radius.into(),
            Self::Gap => skin.geometry.gap.into(),
            Self::Grid => m.grid_width.unwrap_or(default_grid),
        }
    }
    pub fn set(self, skin: &mut Skin, value: u16) {
        let (min, max, _) = self.limits();
        let v = value.clamp(min, max);
        match self {
            Self::Rail => skin.geometry.sidebar_width = v,
            Self::Height => {
                skin.views
                    .get_or_insert_with(Default::default)
                    .metrics
                    .row_height = Some(v)
            }
            Self::Corners => {
                skin.geometry.row_radius = v as u8;
                skin.geometry.toolbar_radius = v as u8;
                skin.geometry.panel_radius = v as u8;
                skin.geometry.preview_radius = v as u8;
            }
            Self::Gap => skin.geometry.gap = v as u8,
            Self::Grid => {
                skin.views
                    .get_or_insert_with(Default::default)
                    .metrics
                    .grid_width = Some(v)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Draft, Measure, SkinRegistry, default_package};
    #[test]
    fn mirror_roundtrip_and_all_metrics_stay_valid() {
        let mut draft = Draft::new(&SkinRegistry::default());
        let original = draft.current.clone();
        assert!(draft.current.mirror());
        assert_ne!(draft.current, original);
        draft.current.skin.validate().unwrap();
        assert!(draft.current.mirror());
        assert_eq!(draft.current, original);
        for m in [
            Measure::Height,
            Measure::Grid,
            Measure::Rail,
            Measure::Corners,
            Measure::Gap,
        ] {
            for (input, expect) in [(0, m.limits().0), (u16::MAX, m.limits().1)] {
                m.set(&mut draft.current.skin, input);
                assert_eq!(m.value(&draft.current.skin, 40, 140), expect);
                draft.current.skin.validate().unwrap();
            }
        }
        assert_eq!(original.skin, default_package().contributes.skin);
    }
}
