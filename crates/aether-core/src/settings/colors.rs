use super::*;
use crate::theme_plugins::ThemeRegistry;

pub const COLOR_ROLES: &[&str] = &[
    "colorIcon",
    "colorSelectedFg",
    "colorSelectedBg",
    "colorHoverFg",
    "colorHoverBg",
    "colorPanelBg",
    "colorTextPrimary",
    "colorTextSecondary",
    "colorBorder",
    "colorDivider",
    "colorShadow",
    "colorActiveIconBg",
    "colorTagSelected",
    "colorSearchBg",
    "colorAppBg",
];

impl Settings {
    pub fn clear_color_overrides(&mut self) {
        for key in COLOR_ROLES {
            self.values.remove(*key);
        }
        self.values.remove("exactPaletteColors");
    }

    /// 显式选择整套主题时清除上一套细节；后续微调继续优先。
    pub fn select_theme_palette(&mut self, plugin: &str, palette: &str) -> Result<()> {
        let mut next = self.clone();
        let mut themes = ThemeRegistry::from_settings(self);
        themes.select(plugin, palette)?;
        next.clear_color_overrides();
        next.set("themePlugins", serde_json::to_value(themes)?)?;
        *self = next;
        Ok(())
    }
}
