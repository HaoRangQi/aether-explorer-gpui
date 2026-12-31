//! 受限原生画布原语：声明展示与局部交互，不包含可执行代码或文件路径。
use crate::{Result, invalid, ui};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Element {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default)]
    pub layout: Layout,
    #[serde(default = "columns")]
    pub columns: u8,
    #[serde(default)]
    pub children: Vec<ui::Node>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(default)]
    pub style: Style,
    #[serde(default)]
    pub hover: Style,
    #[serde(default)]
    pub pressed: Style,
    #[serde(default)]
    pub focused: Style,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_click: Option<Event>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_double_click: Option<Event>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_escape: Option<Event>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default)]
    pub drag_window: bool,
    #[serde(default)]
    pub transition: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resize: Option<Resize>,
}
fn columns() -> u8 {
    1
}
impl Default for Element {
    fn default() -> Self {
        Self {
            id: None,
            layout: Layout::default(),
            columns: 1,
            children: Vec::new(),
            class: None,
            style: Style::default(),
            hover: Style::default(),
            pressed: Style::default(),
            focused: Style::default(),
            when: None,
            on_click: None,
            on_double_click: None,
            on_escape: None,
            label: None,
            drag_window: false,
            transition: false,
            resize: None,
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Layout {
    Row,
    #[default]
    Column,
    Grid,
    Stack,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Resize {
    pub axis: ResizeAxis,
    #[serde(default)]
    pub edge: ResizeEdge,
    pub initial: u16,
    pub min: u16,
    pub max: u16,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ResizeAxis {
    Horizontal,
    Vertical,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ResizeEdge {
    Leading,
    #[default]
    Trailing,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Fill {
    Fill,
    Auto,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Length {
    Dp(u16),
    Mode(Fill),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Overflow {
    Hidden,
    ScrollX,
    ScrollY,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Shadow {
    Soft,
    Floating,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Gradient {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub angle: u16,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Material {
    #[default]
    Solid,
    Surface,
    Glass,
    ControlGlass,
}

/// 动态布局和工作室只覆盖外观，不改写宿主根据窗口计算的尺寸或行为。
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComponentStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Material>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

impl ComponentStyle {
    pub fn apply(&self, style: &mut Style) {
        style.material = self.material.or(style.material);
        style.radius = self.radius.or(style.radius);
        if let Some(background) = &self.background {
            style.background = Some(background.clone());
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Style {
    pub width: Option<Length>,
    pub height: Option<Length>,
    pub min_width: Option<u16>,
    pub max_width: Option<u16>,
    pub min_height: Option<u16>,
    pub max_height: Option<u16>,
    pub grow: Option<u8>,
    pub shrink: Option<bool>,
    pub gap: Option<u8>,
    pub padding: Option<u8>,
    pub padding_left: Option<u16>,
    pub padding_right: Option<u16>,
    pub padding_top: Option<u16>,
    pub padding_bottom: Option<u16>,
    pub margin: Option<u8>,
    pub radius: Option<u8>,
    pub border: Option<u8>,
    pub border_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<Material>,
    pub background: Option<String>,
    pub foreground: Option<String>,
    pub gradient: Option<Gradient>,
    pub opacity: Option<u8>,
    pub shadow: Option<Shadow>,
    pub font_size: Option<u8>,
    pub font_weight: Option<u16>,
    pub font_family: Option<String>,
    pub absolute: Option<bool>,
    pub left: Option<i16>,
    pub right: Option<i16>,
    pub top: Option<i16>,
    pub bottom: Option<i16>,
    pub overflow: Option<Overflow>,
    pub align: Option<crate::templates::Align>,
    pub justify: Option<crate::templates::Justify>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Event {
    Toggle { state: String },
    Set { state: String, value: bool },
    Command { action: ui::Action },
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Graphic {
    pub symbol: Option<String>,
    pub svg: Option<String>,
    #[serde(default = "graphic_size")]
    pub size: u16,
    pub color: Option<String>,
}
fn graphic_size() -> u16 {
    24
}
pub(crate) fn key(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 48
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}
pub(crate) fn paint(value: &str) -> bool {
    crate::svg::hex_color(value)
        || matches!(
            value,
            "$panel"
                | "$navigation"
                | "$navigationText"
                | "$inspector"
                | "$block"
                | "$workspace"
                | "$text"
                | "$muted"
                | "$border"
                | "$selected"
                | "$selectedText"
                | "$accent"
                | "transparent"
        )
}
impl Element {
    /// 与尺寸、颜色一样，内联声明优先；显式 solid 可以取消类上的玻璃。
    pub fn material(&self, class: Option<&Style>) -> Material {
        self.style
            .material
            .or_else(|| class?.material)
            .unwrap_or_default()
    }
}

impl Style {
    pub(crate) fn validate(&self) -> Result<()> {
        if [self.width, self.height]
            .into_iter()
            .flatten()
            .any(|n| matches!(n,Length::Dp(v) if v>4096))
            || [
                self.min_width,
                self.max_width,
                self.min_height,
                self.max_height,
                self.padding_left,
                self.padding_right,
                self.padding_top,
                self.padding_bottom,
            ]
            .into_iter()
            .flatten()
            .any(|n| n > 4096)
            || self
                .min_width
                .zip(self.max_width)
                .is_some_and(|(a, b)| a > b)
            || self
                .min_height
                .zip(self.max_height)
                .is_some_and(|(a, b)| a > b)
            || self.grow.is_some_and(|v| v > 12)
            || self.opacity.is_some_and(|v| v > 100)
            || [self.gap, self.padding, self.margin, self.radius]
                .into_iter()
                .flatten()
                .any(|v| v > 128)
            || self.border.is_some_and(|v| v > 8)
            || self.font_size.is_some_and(|v| !(8..=96).contains(&v))
            || self.font_weight.is_some_and(|v| !(100..=900).contains(&v))
            || self
                .font_family
                .as_ref()
                .is_some_and(|s| s.is_empty() || s.len() > 64 || s.chars().any(char::is_control))
            || [self.left, self.right, self.top, self.bottom]
                .into_iter()
                .flatten()
                .any(|v| !(-4096..=4096).contains(&v))
        {
            return Err(invalid("Canvas style dimensions exceed their limits"));
        }
        if [&self.background, &self.foreground, &self.border_color]
            .into_iter()
            .flatten()
            .any(|s| !paint(s))
        {
            return Err(invalid("Canvas colors require #RRGGBB or a semantic color"));
        }
        if self.material.unwrap_or_default() != Material::Solid && self.gradient.is_some() {
            return Err(invalid("Canvas gradients require solid material"));
        }
        if self
            .gradient
            .as_ref()
            .is_some_and(|g| !paint(&g.from) || !paint(&g.to) || g.angle > 360)
        {
            return Err(invalid("Invalid canvas gradient"));
        }
        Ok(())
    }
}
impl Graphic {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.symbol.is_some() == self.svg.is_some()
            || self.svg.is_some() && self.color.is_some()
            || !(8..=1024).contains(&self.size)
            || self.symbol.as_ref().is_some_and(|s| !key(s))
            || self.color.as_ref().is_some_and(|s| !paint(s))
        {
            return Err(invalid(
                "Graphic requires a symbol or safe inline SVG and size 8–1024",
            ));
        }
        if let Some(svg) = &self.svg {
            crate::svg::validate(svg)?;
        }
        Ok(())
    }
}
