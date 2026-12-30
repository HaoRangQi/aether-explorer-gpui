//! 窗格排列与每个浏览器的列表、网格或 Miller 展示方式相互独立。
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PaneLayout {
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
pub enum Bands {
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

    /// 外层先划分为行或列，数值为各行或列内沿另一轴划分的窗格数。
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

/// 先按外层，再逐行或逐列保存分隔点。四个窗格最多只需三个万分比。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Dividers(pub [u16; 3]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub offset: usize,
    pub count: usize,
}

impl Bands {
    pub fn outer(self) -> Run {
        Run {
            offset: 0,
            count: self.sizes().len(),
        }
    }

    pub fn inner(self, band: usize) -> Run {
        let sizes = self.sizes();
        Run {
            offset: sizes.len() - 1 + sizes[..band].iter().map(|n| n - 1).sum::<usize>(),
            count: sizes[band],
        }
    }
}

impl Run {
    pub fn edge(self, dividers: Dividers, i: usize) -> u16 {
        if i == 0 {
            0
        } else if i == self.count {
            10000
        } else {
            dividers.0[self.offset + i - 1]
        }
    }

    pub fn reset(self, dividers: &mut Dividers) {
        for i in 1..self.count {
            dividers.0[self.offset + i - 1] = ((i * 10000 + self.count / 2) / self.count) as u16;
        }
    }
}

impl PaneLayout {
    fn runs(self) -> impl Iterator<Item = Run> {
        let bands = self.bands();
        std::iter::once(bands.outer()).chain((0..bands.sizes().len()).map(move |i| bands.inner(i)))
    }

    pub fn equal(self) -> Dividers {
        let mut dividers = Dividers::default();
        for run in self.runs() {
            run.reset(&mut dividers);
        }
        dividers
    }

    pub(super) fn accepts(self, dividers: Dividers) -> bool {
        dividers.0[self.count() - 1..].iter().all(|v| *v == 0)
            && self.runs().all(|run| {
                (0..run.count).all(|i| {
                    run.edge(dividers, i + 1)
                        .saturating_sub(run.edge(dividers, i))
                        >= 500
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_layout_owns_exactly_one_fewer_cuts_than_panes() {
        for layout in PaneLayout::ALL {
            let even = layout.equal();
            assert!(layout.accepts(even));
            assert_eq!(
                even.0.iter().filter(|&&n| n > 0).count(),
                layout.count() - 1
            );
            for i in 0..3 {
                let mut invalid = even;
                invalid.0[i] = 1;
                assert!(!layout.accepts(invalid));
            }
        }
        assert_eq!(PaneLayout::Grid.equal().0, [5000; 3]);
        assert_eq!(PaneLayout::FourRows.equal().0, [2500, 5000, 7500]);
        assert!(!PaneLayout::FourColumns.accepts(Dividers([3000, 2900, 6500])));
    }
}
