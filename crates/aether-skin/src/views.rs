//! 文件容器的展示合同；行身份、虚拟化、选择和执行仍属于宿主。
use crate::{
    Result, invalid,
    templates::{Node, Scope},
};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Views {
    pub row: Option<Node>,
    pub header: Option<Node>,
    pub heading: Option<Node>,
    pub cell: Option<Node>,
    pub tree: Option<Node>,
    pub columns: Option<Node>,
    pub preview: Option<Node>,
    pub detail: Option<Node>,
    pub empty: Option<Node>,
    pub loading: Option<Node>,
    pub error: Option<Node>,
    #[serde(default)]
    pub metrics: Metrics,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Metrics {
    pub row_height: Option<u16>,
    pub header_height: Option<u16>,
    pub grid_width: Option<u16>,
    pub grid_height: Option<u16>,
    pub column_height: Option<u16>,
}
impl Views {
    pub(crate) fn validate(&self) -> Result<()> {
        for (name, node, scope) in [
            ("row", &self.row, Scope::Frame),
            ("header", &self.header, Scope::Frame),
            ("heading", &self.heading, Scope::Heading),
            ("cell", &self.cell, Scope::Cell),
            ("tree", &self.tree, Scope::File),
            ("columns", &self.columns, Scope::File),
            ("preview", &self.preview, Scope::Preview),
            ("detail", &self.detail, Scope::Detail),
            ("empty", &self.empty, Scope::State),
            ("loading", &self.loading, Scope::State),
            ("error", &self.error, Scope::State),
        ] {
            if let Some(node) = node {
                node.validate(scope)
                    .map_err(|e| format!("views.{name}: {e}"))?;
            }
        }
        let m = self.metrics;
        for (value, min, max) in [
            (m.row_height, 24, 160),
            (m.header_height, 24, 120),
            (m.grid_width, 100, 600),
            (m.grid_height, 84, 600),
            (m.column_height, 24, 160),
        ] {
            if value.is_some_and(|v| !(min..=max).contains(&v)) {
                return Err(invalid("File view metrics exceed usable limits"));
            }
        }
        Ok(())
    }
}
