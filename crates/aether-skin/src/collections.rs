//! 集合来源仅指向宿主已有导航投影，不能携带路径或可执行动作。
use crate::{Result, invalid, templates};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Favorites,
    Devices,
    Tags,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Axis {
    Row,
    #[default]
    Column,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    pub source: Source,
    pub template: templates::Node,
    #[serde(default)]
    pub axis: Axis,
    #[serde(default = "width")]
    pub width: u16,
    #[serde(default = "gap")]
    pub gap: u8,
}
fn width() -> u16 {
    208
}
fn gap() -> u8 {
    4
}
impl Repeat {
    pub(crate) fn validate(&self) -> Result<usize> {
        if !(120..=360).contains(&self.width) || self.gap > 16 {
            return Err(invalid("Repeat requires width 120–360 and gap ≤ 16"));
        }
        self.template.validate(templates::Scope::Navigation)
    }
}
