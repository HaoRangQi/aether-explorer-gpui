//! 窗格排列与每个浏览器的列表、网格或 Miller 展示方式相互独立。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaneLayout {
    Single,
    SideBySide,
    Stacked,
    Grid,
    LeftMain,
    RightMain,
    TopMain,
    BottomMain,
    ThreeRows,
    ThreeColumns,
    FourColumns,
    FourRows,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bands {
    Rows(&'static [usize]),
    Columns(&'static [usize]),
}

impl Bands {
    pub fn sizes(self) -> &'static [usize] {
        match self {
            Self::Rows(sizes) | Self::Columns(sizes) => sizes,
        }
    }

    pub fn rows(self) -> usize {
        match self {
            Self::Rows(rows) => rows.len(),
            Self::Columns(columns) => columns.iter().copied().max().unwrap_or(1),
        }
    }
}

impl PaneLayout {
    pub const ALL: [Self; 12] = [
        Self::Single,
        Self::SideBySide,
        Self::Stacked,
        Self::Grid,
        Self::LeftMain,
        Self::RightMain,
        Self::TopMain,
        Self::BottomMain,
        Self::ThreeRows,
        Self::ThreeColumns,
        Self::FourColumns,
        Self::FourRows,
    ];

    /// 外层先等分为行或列，数值为各行或列内沿另一轴等分的窗格数。
    pub fn bands(self) -> Bands {
        use Bands::*;
        match self {
            Self::Single => Rows(&[1]),
            Self::SideBySide => Rows(&[2]),
            Self::Stacked => Rows(&[1, 1]),
            Self::Grid => Rows(&[2, 2]),
            Self::LeftMain => Columns(&[1, 2]),
            Self::RightMain => Columns(&[2, 1]),
            Self::TopMain => Rows(&[1, 2]),
            Self::BottomMain => Rows(&[2, 1]),
            Self::ThreeRows => Rows(&[1, 1, 1]),
            Self::ThreeColumns => Rows(&[3]),
            Self::FourColumns => Rows(&[4]),
            Self::FourRows => Rows(&[1, 1, 1, 1]),
        }
    }

    pub fn count(self) -> usize {
        self.bands().sizes().iter().sum()
    }
}

/// 主按钮收起再展开时回到上次选择的排列，首次展开沿用各皮肤的默认布局。
#[derive(Clone, Copy, Debug)]
pub(super) struct LayoutChoice {
    pub expanded: bool,
    split: PaneLayout,
}

impl LayoutChoice {
    pub fn new(layout: PaneLayout) -> Self {
        let expanded = layout != PaneLayout::Single;
        Self {
            expanded,
            split: if expanded {
                layout
            } else {
                PaneLayout::SideBySide
            },
        }
    }

    pub fn current(self) -> PaneLayout {
        if self.expanded {
            self.split
        } else {
            PaneLayout::Single
        }
    }

    pub fn split_count(self) -> usize {
        self.split.count()
    }

    pub fn select(&mut self, layout: PaneLayout) {
        if layout == PaneLayout::Single {
            self.expanded = false;
        } else {
            *self = Self::new(layout);
        }
    }
}
