//! 只定义声明式展示协议。无文件系统、配置库、窗口或业务命令依赖。
pub mod canvas;
pub mod collections;
pub mod compatibility;
mod composition;
mod registry;
pub mod templates;
pub mod ui;
pub mod views;
pub use aether_plugin_protocol::declaration::DeclarationError;
pub use registry::*;
pub mod svg;
pub use composition::{Composition, Edge, Region, Regions};
use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, String>;
fn invalid(message: impl Into<String>) -> String {
    message.into()
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Skin {
    pub layout: Layout,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub layout_styles: std::collections::BTreeMap<String, canvas::ComponentStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<Box<ui::Ui>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub templates: Option<templates::Templates>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub views: Option<views::Views>,
    pub geometry: Geometry,
    pub light: Option<Palette>,
    pub dark: Option<Palette>,
    pub banner: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Palette {
    pub seed: String,
    pub selected: String,
    pub ink: String,
    pub navigation: Option<Surface>,
    pub inspector: Option<Surface>,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Surface {
    pub background: String,
    pub ink: String,
    pub muted: String,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Copy)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Geometry {
    pub panel_radius: u8,
    pub row_radius: u8,
    pub toolbar_radius: u8,
    pub preview_radius: u8,
    pub sidebar_width: u16,
    pub gap: u8,
    pub selection_mark: u8,
    #[serde(default)]
    pub preview_inset: u8,
}
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Copy)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Layout {
    #[serde(default)]
    pub shell: Shell,
    pub navigation: [Slot; 2],
    pub stack: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_side: Option<MainSide>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub composition: Option<Composition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MainSide {
    Left,
    Right,
}

impl Layout {
    /// 正文与两种缩略图使用同一列序；只改变展示位置，不重排逻辑栏或路径历史。
    pub fn workset_columns<T>(self, main: T, auxiliary: T) -> [T; 2] {
        match self.main_side {
            Some(MainSide::Right) => [auxiliary, main],
            _ => [main, auxiliary],
        }
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Shell {
    #[default]
    Classic,
    Sidebar,
    Panorama,
    Transfer,
    Workset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Slot {
    Tabs,
    Sidebar,
}

impl Skin {
    pub fn validate(&self) -> Result<()> {
        let s = self;
        if let Some(templates) = &s.templates {
            templates.validate()?;
        }
        if let Some(views) = &s.views {
            views.validate()?;
        }
        if s.layout.main_side.is_some() && s.layout.shell != Shell::Workset {
            return Err(invalid("mainSide requires the workset shell"));
        }
        if let Some(ui) = &s.ui {
            if s.layout.composition.is_some() {
                return Err(invalid("Choose ui or layout.composition, not both"));
            }
            ui.validate()?;
        }
        if let Some(plan) = &s.layout.composition {
            plan.validate()?;
        }
        if !s.layout_styles.is_empty() {
            if s.ui.is_some() {
                return Err(invalid(
                    "Use element.style or ui.styles instead of layoutStyles with ui",
                ));
            }
            let targets = s.layout_elements();
            for (id, style) in &s.layout_styles {
                if !targets.contains_key(id) {
                    return Err(invalid(format!("Unknown layoutStyles target: {id}")));
                }
                let mut resolved = canvas::Style::default();
                style.apply(&mut resolved);
                resolved.validate()?;
            }
        }
        let g = s.geometry;
        if s.layout.navigation[0] == s.layout.navigation[1]
            || !(196..=300).contains(&g.sidebar_width)
            || !(4..=20).contains(&g.gap)
            || g.selection_mark > 4
            || g.preview_inset > 16
            || [
                g.panel_radius,
                g.row_radius,
                g.toolbar_radius,
                g.preview_radius,
            ]
            .into_iter()
            .any(|r| r > 32)
        {
            return Err(invalid("Invalid navigation slots or skin dimensions"));
        }
        if let Some(banner) = &s.banner {
            svg::validate(banner)?;
        }
        if s.light.is_some() != s.dark.is_some() {
            return Err(invalid(
                "Skin requires both light and dark palettes or neither",
            ));
        }
        for p in s.light.iter().chain(&s.dark) {
            if ![&p.seed, &p.selected, &p.ink]
                .into_iter()
                .all(|s| svg::hex_color(s))
            {
                return Err(invalid("Expected #RRGGBB skin colors"));
            }
            if contrast(&p.selected, &p.ink) < 4.5 {
                return Err(invalid("Skin selection contrast must reach 4.5:1"));
            }
            for surface in p.navigation.iter().chain(&p.inspector) {
                if ![&surface.background, &surface.ink, &surface.muted]
                    .into_iter()
                    .all(|color| svg::hex_color(color))
                {
                    return Err(invalid("Expected #RRGGBB skin surface colors"));
                }
                if contrast(&surface.background, &surface.ink) < 4.5
                    || contrast(&surface.background, &surface.muted) < 4.5
                {
                    return Err(invalid("Skin surface text contrast must reach 4.5:1"));
                }
            }
        }
        Ok(())
    }
}
fn contrast(a: &str, b: &str) -> f64 {
    let luminance = |s: &str| {
        let linear = |i| {
            let x = f64::from(u8::from_str_radix(&s[i..i + 2], 16).expect("validated hex")) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(1) + 0.7152 * linear(3) + 0.0722 * linear(5) + 0.05
    };
    let (a, b) = (luminance(a), luminance(b));
    a.max(b) / a.min(b)
}
