use crate::{app::Explorer, state::Page, theme};
use aether_core::{
    Settings,
    skin_plugins::{Palette, Shell, Skin, SkinRegistry, Slot, Surface},
};
use gpui_kit::{prelude::*, *};
use std::sync::Arc;
pub(crate) struct Appearance {
    pub skin: Arc<Skin>,
    pub banner: Option<Arc<Image>>,
    pub vertical: bool,
    pub(super) dock: Option<super::composition::Dock>,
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
        Self {
            skin: Arc::new(skin),
            banner,
            vertical,
            dock: None,
            follow_theme: registry.follow_theme,
        }
    }
    fn palette(&self, dark: bool) -> Option<&Palette> {
        if self.follow_theme {
            return None;
        }
        self.declared_palette(dark)
    }
    fn declared_palette(&self, dark: bool) -> Option<&Palette> {
        if dark {
            &self.skin.dark
        } else {
            &self.skin.light
        }
        .as_ref()
    }
    pub(crate) fn banner_colors(&self, dark: bool) -> Option<SurfaceColors> {
        self.banner.as_ref()?;
        self.declared_palette(dark)?
            .navigation
            .as_ref()
            .and_then(SurfaceColors::from_surface)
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
        self.shell() != Shell::Classic || self.composed()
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
    pub(crate) fn render_navigation(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let layout = self.appearance.skin.layout;
        let height = f32::from(window.viewport_size().height);
        let visible = self.sidebar_visible && self.page != Page::Settings;
        let stacked = self.stacked_nav();
        let mut children = Vec::new();
        let banner = self
            .appearance
            .banner
            .clone()
            .filter(|_| visible && height >= 640.);
        let width = f32::from(self.geometry().sidebar_width);
        for slot in layout.navigation {
            match slot {
                Slot::Tabs if self.vertical_tabs() => {
                    let tabs = self.render_vertical_tabs(cx);
                    if stacked {
                        children.push(
                            div()
                                .w_full()
                                .flex_shrink_0()
                                .h(px(stacked_tabs_height(self.vertical_tab_rows(), height)))
                                .child(tabs)
                                .into_any_element(),
                        )
                    } else {
                        children.push(tabs)
                    }
                }
                Slot::Sidebar if visible => {
                    let sidebar = self.render_sidebar(cx);
                    if stacked {
                        children.push(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_h_0()
                                .child(sidebar)
                                .into_any_element(),
                        )
                    } else if let Some(image) = banner.clone() {
                        children.push(
                            div()
                                .w(px(width))
                                .flex_shrink_0()
                                .flex()
                                .flex_col()
                                .child(scenery(image, width))
                                .child(div().flex().flex_col().min_h_0().flex_1().child(sidebar))
                                .into_any_element(),
                        )
                    } else {
                        children.push(sidebar)
                    }
                }
                _ => {}
            }
        }
        if stacked {
            vec![
                div()
                    .w(px(width))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .rounded(px(self.geometry().panel_radius.into()))
                    .overflow_hidden()
                    .bg(self.navigation_tokens().block)
                    .when_some(banner, |d, image| d.child(scenery(image, width)))
                    .children(children)
                    .into_any_element(),
            ]
        } else {
            children
        }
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
fn stacked_tabs_height(rows: usize, viewport_height: f32) -> f32 {
    (100. + rows as f32 * 44.).clamp(144., (viewport_height * 0.4).clamp(144., 280.))
}
fn scenery(image: Arc<Image>, width: f32) -> impl IntoElement {
    img(image)
        .w_full()
        .h(px(width * 92. / 260.))
        .flex_shrink_0()
        .object_fit(ObjectFit::Cover)
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let colors = appearance.banner_colors(false).unwrap();
        assert_eq!(colors.ink, rgb(0xEDE7FA));
        assert!(appearance.banner_colors(true).is_some());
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
    fn stacked_tabs_grow_with_content_but_leave_room_for_locations() {
        assert_eq!(stacked_tabs_height(1, 800.), 144.);
        assert_eq!(stacked_tabs_height(4, 800.), 276.);
        assert_eq!(stacked_tabs_height(12, 800.), 280.);
        assert_eq!(stacked_tabs_height(12, 600.), 240.);
        assert_eq!(stacked_tabs_height(0, 300.), 144.);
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
