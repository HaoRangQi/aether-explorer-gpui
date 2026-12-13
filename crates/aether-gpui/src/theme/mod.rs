use aether_core::Settings;
use gpui_kit::{App, FontWeight, Pixels, Rgba, SharedString, Window, WindowAppearance, px};
pub use gpui_kit_material::theme::color;
use gpui_kit_material::{
    color::{
        Color, ColorRole, Scheme,
        dynamic::{Hct, SeedScheme, Variant},
    },
    theme,
};
use std::cell::{Cell, RefCell};
mod exact;
pub(crate) mod glass;
#[cfg(test)]
mod inspiration_tests;
mod plugin;
#[cfg(test)]
mod seed_tests;
pub(crate) mod transparency;
pub(crate) use plugin::exact_palette_colors;
use plugin::with_overrides;
pub(crate) use plugin::{ELEGANCE_V2_ID, active_palette, supports_theme_plugin};
pub use plugin::{preview_theme_tokens, scheme_for_settings, surface_seed};
pub use transparency::{color_hex, parse_rgba};
pub const DEFAULT_SEED: u32 = 0x78D7C1;
pub const SEEDS: &[(&str, u32)] = &[
    ("白色", 0xFFFFFF),
    ("黑色", 0x000000),
    ("豆芽绿", 0xC7EDCC),
    ("薄荷", DEFAULT_SEED),
    ("鸢尾", 0xCFB8F4),
    ("樱粉", 0xE8B2CD),
    ("晴空", 0x91CBF7),
    ("蜜桃", 0xFFB98C),
    ("鼠尾草", 0x789262),
    ("天空", 0x5B8FB9),
    ("紫藤", 0x9A86B7),
    ("玫瑰", 0xBC7C8F),
    ("琥珀", 0xC39B56),
    ("石墨", 0x73817A),
    ("青瓷", 0x6EAAA0),
    ("海盐", 0x83B3BD),
    ("胭脂", 0xB86372),
    ("秋香", 0xA9A45E),
    ("黛蓝", 0x586F91),
    ("杏仁", 0xC9A78A),
    ("藤萝", 0xA894BE),
    ("松烟", 0x59756A),
    ("月白", 0xA6BBC2),
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkbenchTokens {
    pub icon: Rgba,
    pub selected_fg: Rgba,
    pub selected_bg: Rgba,
    pub hover_fg: Rgba,
    pub hover_bg: Rgba,
    pub panel: Rgba,
    pub text: Rgba,
    pub secondary: Rgba,
    pub border: Rgba,
    pub divider: Rgba,
    pub shadow: Rgba,
    pub active_icon: Rgba,
    pub selected_tag: Rgba,
    pub search: Rgba,
    /// 原色底布供色板预览使用，工作区使用承载正文的表面。
    pub app: Rgba,
    pub workspace: Rgba,
}
type PreviewScheme = (u32, Option<u32>, bool, Scheme);

thread_local! {
    static TOKENS:RefCell<Option<WorkbenchTokens>>=const{RefCell::new(None)};
    static THEME_GENERATION:Cell<u64>=const{Cell::new(0)};
    static TEXT_SCALE:Cell<f32>=const{Cell::new(1.)};
    static PREVIEW_SCHEMES:RefCell<Vec<PreviewScheme>>=const{RefCell::new(Vec::new())};
}
pub fn tokens() -> WorkbenchTokens {
    TOKENS.with(|v| v.borrow().unwrap_or_else(|| resolve(&Settings::default())))
}
pub fn font_family(settings: &Settings) -> SharedString {
    match settings.string("fontFamily") {
        "" | "system" => ".AppleSystemUIFont".into(),
        family => family.to_owned().into(),
    }
}
pub fn text_size(base: f32) -> Pixels {
    TEXT_SCALE.with(|scale| px(base * scale.get()))
}
pub fn font_weight(base: FontWeight) -> FontWeight {
    gpui_kit_material::tokens::typography::resolve_font_weight(base)
}
fn text_scale(settings: &Settings) -> f32 {
    settings.number("fontSize").clamp(12., 20.) as f32 / 14.
}
pub fn parse_hex(value: &str) -> Option<u32> {
    if value.len() != 7 || !value.starts_with('#') {
        return None;
    }
    u32::from_str_radix(&value[1..], 16).ok()
}
pub fn seed(settings: &Settings) -> u32 {
    plugin::active_palette(settings)
        .and_then(|palette| parse_hex(&palette.seed))
        .or_else(|| parse_hex(settings.string("accentColor")))
        .unwrap_or(DEFAULT_SEED)
}
pub fn resolve(settings: &Settings) -> WorkbenchTokens {
    resolve_with(
        &plugin::effective_settings(settings, theme::is_dark()),
        color,
    )
}

/// 候选色板与工作台使用同一解析器，显式颜色覆盖继续优先。
pub fn preview_tokens(seed: u32, dark: bool, settings: &Settings) -> WorkbenchTokens {
    let scheme = plugin::cached_scheme(seed, parse_hex(settings.string("surfaceSeed")), dark);
    let scheme = with_overrides(scheme, settings);
    resolve_with(settings, |role| theme::rgba(scheme.get(role)))
}

fn resolve_with(settings: &Settings, role_color: impl Fn(ColorRole) -> Rgba) -> WorkbenchTokens {
    let override_role = |key: &str, role: ColorRole| {
        settings
            .values
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(parse_rgba)
            .unwrap_or_else(|| role_color(role))
    };
    let readable = |key: &str, foreground: Rgba, background: Rgba| {
        if settings
            .values
            .get(key)
            .is_some_and(serde_json::Value::is_string)
        {
            return foreground;
        }
        let to_color = |c: Rgba| Color {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        };
        if to_color(foreground).contrast(to_color(background)) >= 4.5 {
            return foreground;
        }
        if Color::hex(0).contrast(to_color(background))
            >= Color::hex(0xffffff).contrast(to_color(background))
        {
            gpui_kit::rgb(0)
        } else {
            gpui_kit::rgb(0xffffff)
        }
    };
    let selected_bg = override_role("colorSelectedBg", ColorRole::SECONDARY_CONTAINER);
    let hover_bg = override_role("colorHoverBg", ColorRole::SURFACE_CONTAINER);
    let app = override_role("colorAppBg", ColorRole::SURFACE);
    let mut tokens = WorkbenchTokens {
        icon: override_role("colorIcon", ColorRole::PRIMARY),
        selected_fg: readable(
            "colorSelectedFg",
            override_role("colorSelectedFg", ColorRole::ON_SECONDARY_CONTAINER),
            selected_bg,
        ),
        selected_bg,
        hover_fg: readable(
            "colorHoverFg",
            override_role("colorHoverFg", ColorRole::ON_SURFACE),
            hover_bg,
        ),
        hover_bg,
        panel: override_role("colorPanelBg", ColorRole::SURFACE_CONTAINER_LOWEST),
        text: override_role("colorTextPrimary", ColorRole::ON_SURFACE),
        secondary: override_role("colorTextSecondary", ColorRole::ON_SURFACE_VARIANT),
        border: override_role("colorBorder", ColorRole::OUTLINE_VARIANT),
        divider: override_role("colorDivider", ColorRole::OUTLINE_VARIANT),
        shadow: override_role("colorShadow", ColorRole::SHADOW),
        active_icon: override_role("colorActiveIconBg", ColorRole::PRIMARY_CONTAINER),
        selected_tag: override_role("colorTagSelected", ColorRole::TERTIARY_CONTAINER),
        search: override_role("colorSearchBg", ColorRole::SURFACE_CONTAINER_HIGH),
        app,
        workspace: app,
    };
    if settings.bool("exactPaletteColors") {
        exact::ensure_readable_surfaces(&mut tokens);
    }
    tokens
}
pub fn init(seed: u32, dark: bool, font: Option<SharedString>, cx: &mut App) {
    gpui_kit_material::tokens::typography::set_font_family(font);
    gpui_kit_material::motion::set_motion_scheme(
        gpui_kit_material::motion::MotionScheme::Expressive,
    );
    theme::init_component_theme(palette(seed, dark), 1., cx);
    sync_tokens(&Settings::default(), cx);
}
/// 强调色保留来源色特征，阅读表面以同色相和明度建立层次。
/// 保留来源色的明暗与色度差异，深色阅读面也使用同色相。
pub fn palette(seed: u32, _dark: bool) -> Scheme {
    let hct = Hct::from_argb(0xff00_0000 | seed);
    let dark = palette_is_dark(seed);
    let monochrome = matches!(seed, 0xFFFFFF | 0x000000);
    let mut scheme = SeedScheme::new(seed)
        .variant(if monochrome {
            Variant::Monochrome
        } else {
            Variant::Content
        })
        .dark(dark)
        .scheme();
    let surface_chroma = if monochrome {
        0.
    } else {
        (hct.chroma() * 0.35).clamp(2., 14.)
    };
    let light_base = if monochrome {
        (78. + hct.tone() * 0.18).min(94.)
    } else {
        78. + hct.tone() * 0.18
    };
    let dark_base = if monochrome {
        (10. + hct.tone() * 0.12).max(12.)
    } else {
        10. + hct.tone() * 0.12
    };
    let neutral = |tone| Color::argb(Hct::from_hct(hct.hue(), surface_chroma, tone).argb());
    for (role, light, dark_hex) in [
        (ColorRole::SURFACE, light_base, 0x292927),
        (ColorRole::SURFACE_DIM, 87., 0x252523),
        (ColorRole::SURFACE_BRIGHT, 98., 0x41413e),
        (
            ColorRole::SURFACE_CONTAINER_LOWEST,
            (light_base + 4.).min(98.),
            0x292927,
        ),
        (
            ColorRole::SURFACE_CONTAINER_LOW,
            (light_base + 2.).clamp(90., 96.),
            0x30302e,
        ),
        (ColorRole::SURFACE_CONTAINER, light_base, 0x353533),
        (
            ColorRole::SURFACE_CONTAINER_HIGH,
            (light_base - 2.).max(88.),
            0x3b3b38,
        ),
        (
            ColorRole::SURFACE_CONTAINER_HIGHEST,
            (light_base - 4.).max(86.),
            0x42423f,
        ),
        (ColorRole::ON_SURFACE, 10., 0xf1f0ea),
        (ColorRole::ON_SURFACE_VARIANT, 30., 0xcbcac4),
        (ColorRole::OUTLINE, 50., 0x96958e),
        (ColorRole::OUTLINE_VARIANT, 80., 0x55554f),
    ] {
        scheme = scheme.with_role(
            role,
            if dark {
                match role {
                    ColorRole::SURFACE
                    | ColorRole::SURFACE_DIM
                    | ColorRole::SURFACE_CONTAINER_LOWEST
                    | ColorRole::SURFACE_CONTAINER_LOW
                    | ColorRole::SURFACE_CONTAINER => Color::argb(
                        Hct::from_hct(
                            hct.hue(),
                            surface_chroma,
                            dark_base
                                + match role {
                                    ColorRole::SURFACE_DIM => -2.,
                                    ColorRole::SURFACE_CONTAINER_LOW => 3.,
                                    ColorRole::SURFACE_CONTAINER => 6.,
                                    _ => 0.,
                                },
                        )
                        .argb(),
                    ),
                    ColorRole::SURFACE_BRIGHT
                    | ColorRole::SURFACE_CONTAINER_HIGH
                    | ColorRole::SURFACE_CONTAINER_HIGHEST => Color::argb(
                        Hct::from_hct(
                            hct.hue(),
                            surface_chroma.min(8.),
                            Hct::from_argb(0xff00_0000 | dark_hex).tone(),
                        )
                        .argb(),
                    ),
                    _ if monochrome => neutral(Hct::from_argb(0xff00_0000 | dark_hex).tone()),
                    _ => Color::hex(dark_hex),
                }
            } else {
                if matches!(
                    role,
                    ColorRole::SURFACE_BRIGHT
                        | ColorRole::SURFACE_CONTAINER_LOW
                        | ColorRole::SURFACE_CONTAINER_HIGH
                        | ColorRole::SURFACE_CONTAINER_HIGHEST
                ) {
                    Color::argb(Hct::from_hct(hct.hue(), surface_chroma.min(14.), light).argb())
                } else {
                    neutral(light)
                }
            },
        );
    }
    scheme
}

/// 配色的明暗来自自身色样，不来自浅／深主题的调度槽。
pub(super) fn palette_is_dark(seed: u32) -> bool {
    Hct::from_argb(0xff00_0000 | seed).tone() < 65.
}

pub fn apply(seed: u32, dark: bool, font: Option<SharedString>, settings: &Settings, cx: &mut App) {
    gpui_kit_material::tokens::typography::set_font_family(font);
    gpui_kit_material::tokens::typography::set_font_weight(settings.number("fontWeight") as f32);
    TEXT_SCALE.with(|scale| scale.set(text_scale(settings)));
    let scheme = scheme_for_settings(seed, dark, settings);
    let generation = THEME_GENERATION.with(|value| {
        let next = value.get().wrapping_add(1);
        value.set(next);
        next
    });
    let settings = settings.clone();
    if cx.windows().is_empty() {
        theme::init_component_theme(scheme, text_scale(&settings), cx);
        sync_tokens(&settings, cx);
    } else {
        // The Component bridge changes globals, so advance outside Render.
        // Retarget from current paint and retain only the latest frame chain.
        cx.defer(move |cx| {
            if let Some(handle) = cx.windows().first().copied() {
                let _ = handle.update(cx, move |_, window, cx| {
                    advance(scheme, settings, generation, window, cx)
                });
            }
        });
    }
}

fn advance(scheme: Scheme, settings: Settings, generation: u64, window: &mut Window, cx: &mut App) {
    if THEME_GENERATION.with(Cell::get) != generation {
        return;
    }
    let running = theme::advance_component_theme(scheme, text_scale(&settings), window, cx);
    sync_tokens(&settings, cx);
    if running {
        window.on_next_frame(move |window, cx| advance(scheme, settings, generation, window, cx));
    }
}

fn sync_tokens(settings: &Settings, cx: &mut App) {
    let tokens = resolve(settings);
    TOKENS.with(|v| *v.borrow_mut() = Some(tokens));
    let kit = gpui_kit::component::Theme::global_mut(cx);
    kit.font_family = font_family(settings);
    kit.font_size = text_size(14.);
    kit.list_active = tokens.selected_bg.into();
    kit.list_hover = tokens.hover_bg.into();
    kit.table_active = tokens.selected_bg.into();
    kit.table_hover = tokens.hover_bg.into();
}
pub fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}
pub fn surface() -> Rgba {
    tokens().workspace
}

#[derive(Clone, Copy, Debug)]
pub struct MenuColors {
    pub surface: Rgba,
    pub selected: Rgba,
    pub on_selected: Rgba,
}

pub fn menu_colors() -> MenuColors {
    menu_colors_with(color, theme::is_dark())
}

fn menu_colors_with(role: impl Fn(ColorRole) -> Rgba, _dark: bool) -> MenuColors {
    let background = role(ColorRole::SURFACE);
    let background = Color {
        r: background.r,
        g: background.g,
        b: background.b,
        a: background.a,
    };
    let dark = Color::hex(0xffffff).contrast(background) > Color::hex(0).contrast(background);
    let base = role(if dark {
        ColorRole::SURFACE_CONTAINER_HIGH
    } else {
        ColorRole::SURFACE_CONTAINER_LOW
    });
    // 直接消费主题的低彩度表面角色，保留色相与层次，不再额外去色。
    let surface = base;
    MenuColors {
        surface,
        selected: gpui_kit_material::tokens::state::layer(
            surface,
            role(ColorRole::SECONDARY),
            0.12,
        ),
        on_selected: role(ColorRole::ON_SURFACE),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn elegance_palette_uses_its_declared_surface_and_accent_roles_in_both_modes() {
        use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};
        let package = ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-elegance-v2.json"
        ))
        .unwrap();
        let candidate = package
            .contributes
            .palettes
            .iter()
            .find(|p| p.id == "tea-celadon")
            .unwrap();
        let mut registry = ThemeRegistry::default();
        registry.install(package.clone(), true).unwrap();
        registry.set_enabled(&package.id, true).unwrap();
        registry.select(&package.id, &candidate.id).unwrap();
        let mut settings = Settings::default();
        settings
            .set("themePlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        for dark in [false, true] {
            let colors = candidate.colors.as_ref().unwrap();
            let source = if dark { &colors.dark } else { &colors.light };
            let scheme = scheme_for_settings(seed(&settings), dark, &settings);
            let expected = |key: &str| Color::hex(parse_hex(&source[key]).unwrap());
            assert_eq!(scheme.get(ColorRole::SURFACE), expected("colorAppBg"));
            assert_eq!(
                scheme.get(ColorRole::SECONDARY_CONTAINER),
                expected("colorSelectedBg")
            );
            assert_eq!(scheme.get(ColorRole::PRIMARY), expected("colorIcon"));
            let preview = preview_theme_tokens(candidate, dark, &settings);
            assert_eq!(
                preview,
                resolve_with(&plugin::effective_settings(&settings, dark), |role| {
                    theme::rgba(scheme.get(role))
                })
            );
            assert_ne!(preview.app, preview_tokens(0xC04851, dark, &settings).app);
        }
        settings.set("colorPanelBg", "#123456".into()).unwrap();
        assert_eq!(
            preview_theme_tokens(candidate, false, &settings).panel,
            gpui_kit::rgb(
                parse_hex(&candidate.colors.as_ref().unwrap().light["colorPanelBg"]).unwrap()
            )
        );
        assert_eq!(settings.string("colorPanelBg"), "#123456");
        registry.set_enabled(&package.id, false).unwrap();
        settings
            .set("themePlugins", serde_json::to_value(&registry).unwrap())
            .unwrap();
        assert_eq!(
            scheme_for_settings(seed(&settings), false, &settings).get(ColorRole::SURFACE),
            palette(seed(&settings), false).get(ColorRole::SURFACE)
        );
    }

    #[test]
    fn plugin_theme_seed_preserves_base_and_every_official_palette_is_readable() {
        use aether_core::theme_plugins::{ThemePackage, ThemeRegistry};
        let package = ThemePackage::parse(include_bytes!(
            "../../../../plugins/themes/chinese-elegance-v2.json"
        ))
        .unwrap();
        let mut registry = ThemeRegistry::default();
        registry.install(package.clone(), true).unwrap();
        registry.set_enabled(&package.id, true).unwrap();
        let mut settings = Settings::default();
        for p in &package.contributes.palettes {
            registry.select(&package.id, &p.id).unwrap();
            settings
                .set("themePlugins", serde_json::to_value(&registry).unwrap())
                .unwrap();
            assert_eq!(seed(&settings), parse_hex(&p.seed).unwrap());
            assert_eq!(settings.string("accentColor"), "#FFFFFF");
            for dark in [false, true] {
                let scheme = scheme_for_settings(seed(&settings), dark, &settings);
                let panel = preview_theme_tokens(p, dark, &settings).panel;
                for role in [
                    ColorRole::SURFACE,
                    ColorRole::SURFACE_DIM,
                    ColorRole::SURFACE_BRIGHT,
                    ColorRole::SURFACE_CONTAINER_LOWEST,
                    ColorRole::SURFACE_CONTAINER_LOW,
                    ColorRole::SURFACE_CONTAINER,
                    ColorRole::SURFACE_CONTAINER_HIGH,
                    ColorRole::SURFACE_CONTAINER_HIGHEST,
                ] {
                    assert_eq!(
                        theme::rgba(scheme.get(role)),
                        panel,
                        "{} {role:?} dark={dark}",
                        p.id
                    );
                }
                for (text, background) in [
                    (ColorRole::ON_SURFACE, ColorRole::SURFACE),
                    (
                        ColorRole::ON_SURFACE_VARIANT,
                        ColorRole::SURFACE_CONTAINER_HIGH,
                    ),
                    (
                        ColorRole::ON_SECONDARY_CONTAINER,
                        ColorRole::SECONDARY_CONTAINER,
                    ),
                    (ColorRole::ON_PRIMARY, ColorRole::PRIMARY),
                ] {
                    assert!(
                        scheme.get(text).contrast(scheme.get(background)) >= 4.5,
                        "{} dark={dark}",
                        p.name
                    );
                }
                preview_tokens(seed(&settings), dark, &settings);
            }
        }
        settings.set("accentColor", "#123456".into()).unwrap();
        assert_eq!(seed(&settings), 0x123456);
        assert!(ThemeRegistry::from_settings(&settings).active.is_none());
    }

    #[test]
    fn arbitrary_plugin_palette_previews_keep_a_bounded_cache() {
        let settings = Settings::default();
        for i in 0..256 {
            let seed = 0x123400 + i;
            assert_eq!(
                preview_tokens(seed, false, &settings).app,
                theme::rgba(palette(seed, false).get(ColorRole::SURFACE))
            );
        }
        PREVIEW_SCHEMES.with(|schemes| assert_eq!(schemes.borrow().len(), 128));
    }

    #[test]
    fn transparency_is_preserved_by_all_workbench_tokens_and_preview() {
        let mut settings = aether_core::Settings::default();
        for key in [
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
        ] {
            settings.values.insert(key.into(), "#12345680".into());
        }
        for dark in [false, true] {
            let t = super::preview_tokens(0x78d7c1, dark, &settings);
            for value in [
                t.icon,
                t.selected_fg,
                t.selected_bg,
                t.hover_fg,
                t.hover_bg,
                t.panel,
                t.text,
                t.secondary,
                t.border,
                t.divider,
                t.shadow,
                t.active_icon,
                t.selected_tag,
                t.search,
                t.app,
            ] {
                assert_eq!(value, gpui_kit::rgba(0x12345680));
            }
        }
    }
    use super::*;

    #[test]
    fn menu_surfaces_follow_theme_with_readable_states() {
        use gpui_kit_material::tokens::state;
        let as_color = |c: Rgba| Color {
            r: c.r,
            g: c.g,
            b: c.b,
            a: c.a,
        };
        for (_, seed) in SEEDS {
            for dark in [false, true] {
                let scheme = palette(*seed, dark);
                let role = |role| theme::rgba(scheme.get(role));
                let menu = menu_colors_with(role, dark);
                let surface = as_color(menu.surface);
                let selected = as_color(menu.selected);
                let chroma = Hct::from_argb(surface.to_argb()).chroma();
                assert!(
                    chroma <= 16.,
                    "{seed:x} dark={dark}: menu surface chroma {chroma}"
                );
                assert!(
                    Hct::from_argb(selected.to_argb()).chroma() <= 24.,
                    "{seed:x} dark={dark}: selected row is too saturated"
                );
                assert_eq!(
                    menu.surface,
                    role(
                        if Color::hex(0xffffff).contrast(scheme.get(ColorRole::SURFACE))
                            > Color::hex(0).contrast(scheme.get(ColorRole::SURFACE))
                        {
                            ColorRole::SURFACE_CONTAINER_HIGH
                        } else {
                            ColorRole::SURFACE_CONTAINER_LOW
                        }
                    )
                );
                let tone = |c: Color| Hct::from_argb(c.to_argb()).tone();
                let difference = (tone(surface) - tone(selected)).abs();
                assert!(
                    (3.0..=12.0).contains(&difference),
                    "{seed:x} dark={dark}: selected tone difference {difference}"
                );
                let hover = as_color(state::hovered(menu.surface, role(ColorRole::ON_SURFACE)));
                assert!((tone(surface) - tone(hover)).abs() >= 3.);
                for (ink, background) in [
                    (role(ColorRole::ON_SURFACE), surface),
                    (role(ColorRole::ON_SURFACE_VARIANT), surface),
                    (role(ColorRole::ERROR), surface),
                    (menu.on_selected, selected),
                    (role(ColorRole::ON_SURFACE), hover),
                ] {
                    assert!(
                        as_color(ink).contrast(background) >= 4.5,
                        "{seed:x} dark={dark}: menu text contrast"
                    );
                }
            }
        }
        for dark in [false, true] {
            let surface = |seed| {
                let scheme = palette(seed, dark);
                menu_colors_with(|role| theme::rgba(scheme.get(role)), dark).surface
            };
            assert_ne!(surface(0x4ade80), surface(0x38bdf8));
            assert_ne!(surface(0x4ade80), surface(0xe8b2cd));
        }
        for (_, seed) in SEEDS {
            let scheme = palette(*seed, false);
            let role = |role| theme::rgba(scheme.get(role));
            assert_eq!(
                menu_colors_with(role, false).surface,
                menu_colors_with(role, true).surface
            );
        }
    }

    #[test]
    fn forest_keeps_its_color_in_accents_and_reading_surfaces() {
        let scheme = palette(0x4ade80, false);
        let chroma = |role| Hct::from_argb(scheme.get(role).to_argb()).chroma();
        assert!(chroma(ColorRole::PRIMARY) > 45.);
        assert!(chroma(ColorRole::SURFACE) >= 8.);
        assert_ne!(
            scheme.get(ColorRole::SURFACE_CONTAINER_LOWEST),
            Color::hex(0xffffff)
        );
        let tone = |role| Hct::from_argb(scheme.get(role).to_argb()).tone();
        assert!(tone(ColorRole::SURFACE_CONTAINER_LOWEST) > tone(ColorRole::SURFACE));
        assert!(
            tone(ColorRole::SURFACE_CONTAINER_LOWEST) > tone(ColorRole::SURFACE_CONTAINER_HIGH)
        );
    }
    #[test]
    fn selection_tracks_the_chosen_theme_hue() {
        for (_, seed) in SEEDS
            .iter()
            .filter(|(_, seed)| !matches!(seed, 0xFFFFFF | 0x000000))
        {
            for dark in [false, true] {
                let scheme = palette(*seed, dark);
                // Content 可将浅色种子的深色主强调色提亮至纯白，色相应与来源比较。
                let source = Hct::from_argb(0xff00_0000 | seed).hue();
                let selected =
                    Hct::from_argb(scheme.get(ColorRole::SECONDARY_CONTAINER).to_argb()).hue();
                let difference = ((source - selected + 180.).rem_euclid(360.) - 180.).abs();
                assert!(
                    difference < 20.,
                    "selection detached from theme {seed:x} dark={dark}: hue difference {difference}"
                );
            }
        }
    }

    #[test]
    fn built_in_palettes_keep_text_readable_in_both_modes() {
        for (_, seed) in SEEDS {
            for dark in [false, true] {
                let scheme = palette(*seed, dark);
                assert_ne!(
                    scheme.get(ColorRole::SURFACE_CONTAINER_LOW),
                    scheme.get(ColorRole::SURFACE),
                    "{seed:x} dark={dark}: atmosphere gradient needs distinct surfaces"
                );
                for (text, background) in [
                    (ColorRole::ON_SURFACE, ColorRole::SURFACE),
                    (ColorRole::ON_SURFACE, ColorRole::SURFACE_CONTAINER_LOWEST),
                    (ColorRole::ON_SURFACE, ColorRole::SURFACE_CONTAINER_HIGH),
                    (
                        ColorRole::ON_SURFACE_VARIANT,
                        ColorRole::SURFACE_CONTAINER_HIGH,
                    ),
                    (ColorRole::ON_PRIMARY, ColorRole::PRIMARY),
                    (
                        ColorRole::ON_PRIMARY_CONTAINER,
                        ColorRole::PRIMARY_CONTAINER,
                    ),
                    (ColorRole::ERROR, ColorRole::SURFACE_CONTAINER_HIGH),
                    (
                        ColorRole::ON_SECONDARY_CONTAINER,
                        ColorRole::SECONDARY_CONTAINER,
                    ),
                    (
                        ColorRole::ON_SURFACE_VARIANT,
                        ColorRole::SECONDARY_CONTAINER,
                    ),
                    (
                        ColorRole::ON_TERTIARY_CONTAINER,
                        ColorRole::TERTIARY_CONTAINER,
                    ),
                ] {
                    assert!(
                        scheme.get(text).contrast(scheme.get(background)) >= 4.5,
                        "{seed:x} dark={dark} {text:?}/{background:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn palette_previews_use_current_overrides_without_polluting_cached_schemes() {
        let defaults = Settings::default();
        for dark in [false, true] {
            let generated = palette(0x4ade80, dark);
            let original = preview_tokens(0x4ade80, dark, &defaults);
            assert_eq!(original.app, theme::rgba(generated.get(ColorRole::SURFACE)));
            assert_eq!(
                original.panel,
                theme::rgba(generated.get(ColorRole::SURFACE_CONTAINER_LOWEST))
            );
            assert_eq!(
                original.selected_bg,
                theme::rgba(generated.get(ColorRole::SECONDARY_CONTAINER))
            );
            assert_eq!(
                original.icon,
                theme::rgba(generated.get(ColorRole::PRIMARY))
            );

            let mut custom = defaults.clone();
            for key in [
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
            ] {
                custom.values.insert(key.into(), "#345678".into());
            }
            let preview = preview_tokens(0x4ade80, dark, &custom);
            for actual in [
                preview.icon,
                preview.selected_fg,
                preview.selected_bg,
                preview.hover_fg,
                preview.hover_bg,
                preview.panel,
                preview.text,
                preview.secondary,
                preview.border,
                preview.divider,
                preview.shadow,
                preview.active_icon,
                preview.selected_tag,
                preview.search,
                preview.app,
            ] {
                assert_eq!(actual, theme::rgba(Color::hex(0x345678)));
            }
            assert_eq!(preview_tokens(0x4ade80, dark, &defaults), original);
        }
    }

    #[test]
    fn preview_text_override_also_reaches_inherited_hover_text() {
        let mut settings = Settings::default();
        settings
            .values
            .insert("colorTextPrimary".into(), "#123456".into());
        for dark in [false, true] {
            let preview = preview_tokens(0x4ade80, dark, &settings);
            assert_eq!(preview.text, theme::rgba(Color::hex(0x123456)));
            assert_eq!(preview.hover_fg, preview.text);
        }
        settings
            .values
            .insert("colorHoverFg".into(), "#ABCDEF".into());
        assert_eq!(
            preview_tokens(0x4ade80, false, &settings).hover_fg,
            theme::rgba(Color::hex(0xabcdef))
        );
    }

    #[test]
    fn dark_reading_surfaces_keep_theme_hue_and_readable_depth() {
        for (_, seed) in SEEDS.iter().filter(|(_, seed)| palette_is_dark(*seed)) {
            let scheme = palette(*seed, true);
            let surface = Hct::from_argb(scheme.get(ColorRole::SURFACE).to_argb());
            let source = Hct::from_argb(0xff00_0000 | *seed);
            let hue_delta = (surface.hue() - source.hue()).abs();
            if !matches!(seed, 0xFFFFFF | 0x000000) {
                assert!(hue_delta.min(360. - hue_delta) < 10.);
            }
            assert!((10. ..24.).contains(&surface.tone()));
            assert_eq!(
                scheme.get(ColorRole::SURFACE_CONTAINER_LOWEST),
                scheme.get(ColorRole::SURFACE)
            );
            assert_ne!(
                scheme.get(ColorRole::SURFACE_CONTAINER_HIGH),
                scheme.get(ColorRole::SURFACE)
            );
        }
    }
}
