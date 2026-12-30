//! 主按钮只改变可见性。每种排列记住自己的分隔点，不改变目录或视图。
pub(crate) use aether_core::settings::worksets::{Bands, Dividers, PaneLayout, Run};

/// 主按钮收起再展开时回到上次选择的排列，首次展开沿用各皮肤的默认布局。
#[derive(Clone, Debug)]
pub(super) struct LayoutChoice {
    pub expanded: bool,
    focused: bool,
    dividers: [Dividers; PaneLayout::ALL.len()],
    split: PaneLayout,
}

impl LayoutChoice {
    pub fn new(layout: PaneLayout) -> Self {
        let expanded = layout != PaneLayout::Single;
        Self {
            expanded,
            focused: false,
            dividers: PaneLayout::ALL.map(PaneLayout::equal),
            split: if expanded {
                layout
            } else {
                PaneLayout::SideBySide
            },
        }
    }

    pub fn current(&self) -> PaneLayout {
        if self.expanded {
            self.split
        } else {
            PaneLayout::Single
        }
    }

    pub fn saved_layout(&self) -> PaneLayout {
        if self.focused {
            self.split
        } else {
            self.current()
        }
    }
    pub fn dividers(&self) -> Dividers {
        self.dividers[self.saved_layout() as usize]
    }
    pub fn set_dividers(&mut self, dividers: Dividers) {
        self.dividers[self.saved_layout() as usize] = dividers;
    }
    pub fn toggle(&mut self) {
        self.expanded = !self.expanded;
        self.focused = !self.expanded;
    }

    pub fn select(&mut self, layout: PaneLayout) {
        self.focused = false;
        self.expanded = layout != PaneLayout::Single;
        if self.expanded {
            self.split = layout;
        }
    }
}
