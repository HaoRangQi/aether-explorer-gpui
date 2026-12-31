use crate::{app::Explorer, state::Page, theme};
use aether_core::{
    Settings,
    skin_plugins::{Palette, Shell, Skin, SkinRegistry, Surface},
};
use gpui_kit::*;
use std::sync::Arc;
pub(crate) struct Appearance {
    pub id: String,
    pub skin: Arc<Skin>,
    pub ui: Arc<aether_core::skin_plugins::ui::Ui>,
    pub banner: Option<Arc<Image>>,
    pub vertical: bool,
    follow_theme: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct SurfaceColors {
    pub background: Rgba,
    pub ink: Rgba,
    pub muted: Rgba,
}
impl SurfaceColors {
    fn from_surface(surface: &Surface) -> Option<Self> {
        Some(Self {
            background: rgb(theme::parse_hex(&surface.background)?),
            ink: rgb(theme::parse_hex(&surface.ink)?),
            muted: rgb(theme::parse_hex(&surface.muted)?),
        })
    }
    fn apply(self, mut tokens: theme::WorkbenchTokens) -> theme::WorkbenchTokens {
        tokens.text = self.ink;
        tokens.secondary = self.muted;
        tokens.icon = self.muted;
        tokens.block = self.background;
        tokens.panel = self.background;
        tokens.inset = self.ink.opacity(0.06);
        tokens.divider = self.muted.opacity(0.18);
        tokens.border = self.muted.opacity(0.3);
        tokens
    }
}
impl Appearance {
    pub fn new(settings: &Settings) -> Self {
        Self::from_registry(settings, &SkinRegistry::from_settings(settings))
    }
    pub(crate) fn from_registry(settings: &Settings, registry: &SkinRegistry) -> Self {
        let skin = registry.current().contributes.skin.clone();
        let banner = skin
            .banner
            .as_ref()
            .map(|svg| Arc::new(Image::from_bytes(ImageFormat::Svg, svg.as_bytes().to_vec())));
        let vertical = match skin.layout.shell {
            Shell::Sidebar | Shell::Workset => true,
            Shell::Panorama | Shell::Transfer => false,
            Shell::Classic => registry
                .packages
                .iter()
                .find(|p| Some(&p.package.id) == registry.active.as_ref())
                .and_then(|p| p.vertical)
                .unwrap_or_else(|| skin.layout.stack || settings.bool("verticalTabs")),
        };
        let ui = Arc::new(
            skin.resolved_ui(aether_core::skin_plugins::compatibility::Viewport {
                width: 1280.,
                height: 800.,
                tab_rows: 1,
                vertical,
                sidebar: true,
                preview: None,
                dark: false,
            }),
        );
        Self {
            id: registry.current().id.clone(),
            skin: Arc::new(skin),
            ui,
            banner,
            vertical,
            follow_theme: registry.follow_theme,
        }
    }
    fn palette(&self, dark: bool) -> Option<&Palette> {
        if self.follow_theme {
            return None;
        }
        self.declared_palette(dark)
    }
    pub(super) fn uses_skin_colors(&self, dark: bool) -> bool {
        self.palette(dark).is_some()
    }
    fn declared_palette(&self, dark: bool) -> Option<&Palette> {
        if dark {
            &self.skin.dark
        } else {
            &self.skin.light
        }
        .as_ref()
    }
    pub fn paint_settings(&self, base: &Settings, dark: bool) -> Option<(u32, Settings)> {
        let p = self.palette(dark)?;
        let mut s = base.clone();
        s.values.retain(|k, _| {
            !k.starts_with("color")
                && !matches!(
                    k.as_str(),
                    "surfaceSeed" | "themePlugins" | "exactPaletteColors"
                )
        });
        s.values
            .insert("colorSelectedBg".into(), p.selected.clone().into());
        s.values
            .insert("colorSelectedFg".into(), p.ink.clone().into());
        Some((theme::parse_hex(&p.seed)?, s))
    }
}
impl Explorer {
    pub(crate) fn shell(&self) -> Shell {
        self.appearance.skin.layout.shell
    }
    pub(crate) fn fixed_tabs(&self) -> bool {
        self.shell() != Shell::Classic
            || !self
                .appearance
                .ui
                .has_action(aether_core::skin_plugins::ui::Action::TabLayout)
    }
    pub(crate) fn sidebar_shell(&self) -> bool {
        !self.composed() && matches!(self.shell(), Shell::Sidebar | Shell::Workset)
    }
    pub(crate) fn navigation_colors(&self) -> Option<SurfaceColors> {
        self.appearance
            .palette(self.dark)?
            .navigation
            .as_ref()
            .and_then(SurfaceColors::from_surface)
    }
    pub(crate) fn navigation_tokens(&self) -> theme::WorkbenchTokens {
        let tokens = theme::tokens();
        self.navigation_colors()
            .map_or(tokens, |colors| colors.apply(tokens))
    }
    pub(crate) fn scene_tokens(&self) -> theme::WorkbenchTokens {
        let mut tokens = theme::tokens();
        if self.shell() == Shell::Transfer
            && let Some(nav) = self.navigation_colors()
            // 内容行仍用宿主文字色，避免第三方皮肤的深浅导航与内容相反。
            && (Hsla::from(nav.ink).l > 0.5) == (Hsla::from(tokens.text).l > 0.5)
        {
            tokens.workspace = nav.background;
            tokens.panel = nav.background.blend(nav.ink.opacity(0.035));
            tokens.block = nav.background.blend(nav.ink.opacity(0.065));
            tokens.secondary = nav.muted;
        }
        tokens
    }
    pub(crate) fn inspector_colors(&self) -> Option<SurfaceColors> {
        if self.shell() == Shell::Transfer {
            return self.navigation_colors();
        }
        self.declared_inspector()
    }
    pub(crate) fn transfer_accent(&self) -> Option<SurfaceColors> {
        self.declared_inspector()
    }
    fn declared_inspector(&self) -> Option<SurfaceColors> {
        self.appearance
            .palette(self.dark)?
            .inspector
            .as_ref()
            .and_then(SurfaceColors::from_surface)
    }
    pub(crate) fn inspector_tokens(&self) -> theme::WorkbenchTokens {
        let tokens = theme::tokens();
        self.inspector_colors()
            .map_or(tokens, |colors| colors.apply(tokens))
    }
    pub(crate) fn vertical_tabs(&self) -> bool {
        self.appearance.vertical
    }
    pub(crate) fn geometry(&self) -> aether_core::skin_plugins::Geometry {
        self.appearance.skin.geometry
    }
    pub(crate) fn stacked_nav(&self) -> bool {
        self.sidebar_shell()
            || (!self.composed()
                && self.appearance.skin.layout.stack
                && self.sidebar_visible
                && self.page != Page::Settings)
    }
}
pub(crate) fn follow_theme(settings: &mut Settings, key: &str) -> aether_core::Result<()> {
    if key.starts_with("color")
        || matches!(
            key,
            "accentColor" | "surfaceSeed" | "exactPaletteColors" | "themePlugins" | "themeBindings"
        )
    {
        let mut registry = SkinRegistry::from_settings(settings);
        if !registry.follow_theme {
            registry.follow_theme = true;
            settings.set("skinPlugins", serde_json::to_value(registry)?)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn structural_samples_use_matching_light_and_dark_seed_tones() {
        for bytes in [
            include_bytes!("../../../../examples/skins/arc.json").as_slice(),
            include_bytes!("../../../../examples/skins/finder.json").as_slice(),
            include_bytes!("../../../../examples/skins/explorer.json").as_slice(),
        ] {
            let p = aether_core::skin_plugins::SkinPackage::parse(bytes).unwrap();
            let skin = p.contributes.skin;
            assert!(
                !theme::palette_is_dark(theme::parse_hex(&skin.light.unwrap().seed).unwrap()),
                "{} light seed is dark",
                p.id
            );
            assert!(
                theme::palette_is_dark(theme::parse_hex(&skin.dark.unwrap().seed).unwrap()),
                "{} dark seed is light",
                p.id
            );
        }
    }
    fn lan_settings() -> Settings {
        let mut registry = SkinRegistry::default();
        let mut value: serde_json::Value =
            serde_json::from_slice(include_bytes!("../../../../plugins/skins/mulan.json")).unwrap();
        value["contributes"]["skin"]["layout"]["shell"] = "sidebar".into();
        registry
            .install(&serde_json::to_vec(&value).unwrap())
            .unwrap();
        registry.select("new.mulan").unwrap();
        let mut settings = Settings::default();
        settings
            .set("skinPlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        settings
    }

    #[::core::prelude::v1::test]
    fn explicit_theme_owns_colors_without_changing_the_skin_structure() {
        let mut settings = lan_settings();
        let mut registry = SkinRegistry::from_settings(&settings);
        registry.follow_theme = true;
        settings
            .set("skinPlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        settings.set("colorSelectedBg", "#123456".into()).unwrap();
        let appearance = Appearance::new(&settings);
        assert!(appearance.paint_settings(&settings, false).is_none());
        assert!(appearance.palette(false).is_none());
        assert!(appearance.vertical);
        assert_eq!(settings.string("colorSelectedBg"), "#123456");
        assert!(
            serde_json::to_string(appearance.ui.as_ref())
                .unwrap()
                .contains("#EDE7FA")
        );
    }

    #[::core::prelude::v1::test]
    fn sidebar_shell_keeps_vertical_tabs_without_overwriting_classic_preferences() {
        let mut settings = lan_settings();
        let mut registry = SkinRegistry::from_settings(&settings);
        registry.packages[0].vertical = Some(false);
        settings
            .set("skinPlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        assert!(Appearance::new(&settings).vertical);
        registry.select("aether.default").unwrap();
        settings
            .set("skinPlugins", serde_json::to_value(registry).unwrap())
            .unwrap();
        assert!(!Appearance::new(&settings).vertical);
        assert!(!settings.bool("verticalTabs"));
    }

    #[::core::prelude::v1::test]
    fn default_skin_preserves_user_paint_and_layout_preferences() {
        let mut settings = Settings::default();
        settings.set("verticalTabs", true.into()).unwrap();
        let appearance = Appearance::new(&settings);
        assert!(appearance.vertical);
        assert!(appearance.paint_settings(&settings, false).is_none());
        assert!(appearance.paint_settings(&settings, true).is_none());
        assert_eq!(appearance.skin.geometry.preview_inset, 0);
    }
}
