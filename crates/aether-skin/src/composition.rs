//! 从外向内依次停靠，最后的可伸缩区域始终归宿主内容。禁止重复节点和不可用的方向。
use super::{Result, invalid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}
impl Edge {
    pub fn side(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
    pub fn leading(self) -> bool {
        matches!(self, Self::Top | Self::Left)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Region {
    Tabs(Edge),
    Sidebar(Edge),
    Toolbar(Edge),
    Preview(Edge),
    Status(Edge),
}

impl Region {
    pub fn edge(self) -> Edge {
        match self {
            Self::Tabs(e)
            | Self::Sidebar(e)
            | Self::Toolbar(e)
            | Self::Preview(e)
            | Self::Status(e) => e,
        }
    }
}

pub type Regions = [Region; 5];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Composition {
    pub regions: Regions,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compact: Option<Compact>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Compact {
    pub below: u16,
    pub regions: Regions,
}
impl Composition {
    pub fn at_width(&self, width: f32) -> Regions {
        self.compact
            .filter(|c| width < f32::from(c.below))
            .map_or(self.regions, |c| c.regions)
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self
            .compact
            .is_some_and(|c| !(720..=2400).contains(&c.below))
        {
            return Err(invalid("Compact layout breakpoint must be 720–2400 dp"));
        }
        for row in std::iter::once(&self.regions).chain(self.compact.iter().map(|c| &c.regions)) {
            for (index, region) in row.iter().enumerate() {
                if row[..index]
                    .iter()
                    .any(|prev| std::mem::discriminant(prev) == std::mem::discriminant(region))
                {
                    return Err(invalid(
                        "Expected tabs, sidebar, toolbar, preview and status exactly once",
                    ));
                }
                match *region {
                    Region::Sidebar(e) | Region::Preview(e) if !e.side() => {
                        return Err(invalid("Sidebar and preview require left or right"));
                    }
                    Region::Toolbar(e) | Region::Status(e) if e.side() => {
                        return Err(invalid("Toolbar and status require top or bottom"));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_breakpoint_and_axis_are_explicit() {
        let mut regions = [
            Region::Tabs(Edge::Right),
            Region::Preview(Edge::Left),
            Region::Sidebar(Edge::Right),
            Region::Toolbar(Edge::Top),
            Region::Status(Edge::Bottom),
        ];
        let wide = regions;
        regions[0] = Region::Tabs(Edge::Bottom);
        let plan = Composition {
            regions: wide,
            compact: Some(Compact {
                below: 960,
                regions,
            }),
        };
        assert!(plan.validate().is_ok());
        assert!(plan.at_width(960.)[0].edge().side());
        assert!(!plan.at_width(959.9)[0].edge().side());
        assert!(!Edge::Bottom.leading() && Edge::Left.leading() && Edge::Top.leading());
    }
}
