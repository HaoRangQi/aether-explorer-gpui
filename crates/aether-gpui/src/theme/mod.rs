use aether_core::Settings;
use gpui_kit::{App, Rgba, SharedString, Window, WindowAppearance, px};
pub use gpui_kit_material::theme::color;
use gpui_kit_material::{
    color::{
        Color, ColorRole, Scheme,
        dynamic::{Hct, SeedScheme},
    },
    theme,
};
use std::cell::{Cell, RefCell};
pub const DEFAULT_SEED: u32 = 0x78D7C1;
pub const SEEDS: &[(&str, u32)] = &[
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
#[derive(Clone, Copy)]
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
    pub app: Rgba,
}
thread_local! {
    static TOKENS:RefCell<Option<WorkbenchTokens>>=const{RefCell::new(None)};
    static THEME_GENERATION:Cell<u64>=const{Cell::new(0)};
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
pub const LEGACY_PALETTES: &[(&str, [u32; 4])] = &[
    ("Default", [0x007aff, 0xEBE0FF, 0xFFD8E4, 0xC2E7FF]),
    ("Aurora", [0x5eead4, 0x2dd4bf, 0x0d9488, 0x042f2e]),
    ("Sunset", [0xfb923c, 0xf97316, 0xea580c, 0x7c2d12]),
    ("Lavender", [0xa78bfa, 0x8b5cf6, 0x7c3aed, 0x4c1d95]),
    ("Forest", [0x4ade80, 0x22c55e, 0x16a34a, 0x14532d]),
    ("Ocean", [0x38bdf8, 0x0ea5e9, 0x0284c7, 0x0c4a6e]),
    ("Midnight", [0x6366f1, 0x4f46e5, 0x4338ca, 0x312e81]),
    ("Ruby", [0xfb7185, 0xf43f5e, 0xe11d48, 0x881337]),
    ("胭脂", [0xC04851, 0xE3A6A1, 0xF2D7D5, 0x7C1823]),
    ("黛蓝", [0x425066, 0x2F4056, 0x8AA4BE, 0xD8E3E7]),
    ("竹青", [0x789262, 0xA4CAB6, 0xD8E8D1, 0x2B5B45]),
    ("缃叶", [0xECD452, 0xF8E9A1, 0xB9A449, 0x5B4D16]),
    ("霁青", [0x63BBD0, 0xB8E5E3, 0x2E8A99, 0x164C5A]),
    ("紫棠", [0x56004F, 0x8B2671, 0xC57BA3, 0xF0D5E5]),
    ("藕荷", [0xA7535A, 0xD6A0A6, 0xF0D7DA, 0x6E3338]),
    ("秋香", [0xD9B611, 0xF1D86A, 0xFFF4B8, 0x7A5C00]),
];
pub fn parse_hex(value: &str) -> Option<u32> {
    if value.len() != 7 || !value.starts_with('#') {
        return None;
    }
    u32::from_str_radix(&value[1..], 16).ok()
}
pub fn resolve(settings: &Settings) -> WorkbenchTokens {
    let override_role = |key: &str, role: ColorRole| {
        settings
            .values
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(parse_hex)
            .map(|hex| theme::rgba(Color::hex(hex)))
            .unwrap_or_else(|| color(role))
    };
    WorkbenchTokens {
        icon: override_role("colorIcon", ColorRole::PRIMARY),
        selected_fg: override_role("colorSelectedFg", ColorRole::ON_SECONDARY_CONTAINER),
        selected_bg: override_role("colorSelectedBg", ColorRole::SECONDARY_CONTAINER),
        hover_fg: override_role("colorHoverFg", ColorRole::ON_SURFACE),
        hover_bg: override_role("colorHoverBg", ColorRole::SURFACE_CONTAINER),
        panel: override_role("colorPanelBg", ColorRole::SURFACE_CONTAINER_LOWEST),
        text: override_role("colorTextPrimary", ColorRole::ON_SURFACE),
        secondary: override_role("colorTextSecondary", ColorRole::ON_SURFACE_VARIANT),
        border: override_role("colorBorder", ColorRole::OUTLINE_VARIANT),
        divider: override_role("colorDivider", ColorRole::OUTLINE_VARIANT),
        shadow: override_role("colorShadow", ColorRole::SHADOW),
        active_icon: override_role("colorActiveIconBg", ColorRole::PRIMARY_CONTAINER),
        selected_tag: override_role("colorTagSelected", ColorRole::TERTIARY_CONTAINER),
        search: override_role("colorSearchBg", ColorRole::SURFACE_CONTAINER_HIGH),
        app: override_role("colorAppBg", ColorRole::SURFACE),
    }
}
pub fn init(seed: u32, dark: bool, font: Option<SharedString>, cx: &mut App) {
    gpui_kit_material::tokens::typography::set_font_family(font);
    gpui_kit_material::motion::set_motion_scheme(
        gpui_kit_material::motion::MotionScheme::Expressive,
    );
    theme::init_component_theme(palette(seed, dark), 1., cx);
    sync_tokens(&Settings::default(), cx);
}
/// Primary keeps the chosen hue. Rose and iris companions distinguish selection
/// and supporting actions, with low-chroma neutral surfaces for reading files.
pub fn palette(seed: u32, dark: bool) -> Scheme {
    let hct = Hct::from_argb(0xff00_0000 | seed);
    let companion =
        |offset: f64| Hct::from_hct((hct.hue() + offset) % 360., 36., 78.).argb() & 0x00ff_ffff;
    let mut scheme = SeedScheme::new(seed).dark(dark).scheme();
    let rose = SeedScheme::new(companion(150.)).dark(dark).scheme();
    let iris = SeedScheme::new(companion(110.)).dark(dark).scheme();
    for (target, source) in [
        (ColorRole::SECONDARY, ColorRole::PRIMARY),
        (ColorRole::ON_SECONDARY, ColorRole::ON_PRIMARY),
        (ColorRole::SECONDARY_CONTAINER, ColorRole::PRIMARY_CONTAINER),
        (
            ColorRole::ON_SECONDARY_CONTAINER,
            ColorRole::ON_PRIMARY_CONTAINER,
        ),
        (ColorRole::SECONDARY_FIXED, ColorRole::PRIMARY_FIXED),
        (ColorRole::SECONDARY_FIXED_DIM, ColorRole::PRIMARY_FIXED_DIM),
        (ColorRole::ON_SECONDARY_FIXED, ColorRole::ON_PRIMARY_FIXED),
        (
            ColorRole::ON_SECONDARY_FIXED_VARIANT,
            ColorRole::ON_PRIMARY_FIXED_VARIANT,
        ),
    ] {
        scheme = scheme.with_role(target, rose.get(source));
    }
    for (target, source) in [
        (ColorRole::TERTIARY, ColorRole::PRIMARY),
        (ColorRole::ON_TERTIARY, ColorRole::ON_PRIMARY),
        (ColorRole::TERTIARY_CONTAINER, ColorRole::PRIMARY_CONTAINER),
        (
            ColorRole::ON_TERTIARY_CONTAINER,
            ColorRole::ON_PRIMARY_CONTAINER,
        ),
        (ColorRole::TERTIARY_FIXED, ColorRole::PRIMARY_FIXED),
        (ColorRole::TERTIARY_FIXED_DIM, ColorRole::PRIMARY_FIXED_DIM),
        (ColorRole::ON_TERTIARY_FIXED, ColorRole::ON_PRIMARY_FIXED),
        (
            ColorRole::ON_TERTIARY_FIXED_VARIANT,
            ColorRole::ON_PRIMARY_FIXED_VARIANT,
        ),
    ] {
        scheme = scheme.with_role(target, iris.get(source));
    }
    let neutral = |tone| Color::argb(Hct::from_hct((hct.hue() + 110.) % 360., 5., tone).argb());
    // Dark surfaces follow the user's charcoal reference rather than near-black HCT tones.
    for (role, light, dark_hex) in [
        (ColorRole::SURFACE, 98., 0x292927),
        (ColorRole::SURFACE_DIM, 87., 0x252523),
        (ColorRole::SURFACE_BRIGHT, 98., 0x41413e),
        (ColorRole::SURFACE_CONTAINER_LOWEST, 100., 0x292927),
        (ColorRole::SURFACE_CONTAINER_LOW, 96., 0x30302e),
        (ColorRole::SURFACE_CONTAINER, 94., 0x353533),
        (ColorRole::SURFACE_CONTAINER_HIGH, 92., 0x3b3b38),
        (ColorRole::SURFACE_CONTAINER_HIGHEST, 90., 0x42423f),
        (ColorRole::ON_SURFACE, 10., 0xf1f0ea),
        (ColorRole::ON_SURFACE_VARIANT, 30., 0xcbcac4),
        (ColorRole::OUTLINE, 50., 0x96958e),
        (ColorRole::OUTLINE_VARIANT, 80., 0x55554f),
    ] {
        scheme = scheme.with_role(
            role,
            if dark {
                Color::hex(dark_hex)
            } else {
                neutral(light)
            },
        );
    }
    scheme
}

pub fn apply(seed: u32, dark: bool, font: Option<SharedString>, settings: &Settings, cx: &mut App) {
    gpui_kit_material::tokens::typography::set_font_family(font);
    let mut scheme = palette(seed, dark);
    for (key, role) in [
        ("colorTextPrimary", ColorRole::ON_SURFACE),
        ("colorTextSecondary", ColorRole::ON_SURFACE_VARIANT),
        ("colorSearchBg", ColorRole::SURFACE_CONTAINER_HIGH),
        ("colorAppBg", ColorRole::SURFACE),
    ] {
        if let Some(hex) = settings
            .values
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(parse_hex)
        {
            scheme = scheme.with_role(role, Color::hex(hex));
        }
    }
    let generation = THEME_GENERATION.with(|value| {
        let next = value.get().wrapping_add(1);
        value.set(next);
        next
    });
    let settings = settings.clone();
    if cx.windows().is_empty() {
        theme::init_component_theme(scheme, 1., cx);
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
    let running = theme::advance_component_theme(scheme, 1., window, cx);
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
    kit.font_size = px(14.);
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
    tokens().app
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn built_in_palettes_keep_text_readable_in_both_modes() {
        for (_, seed) in SEEDS {
            for dark in [false, true] {
                let scheme = palette(*seed, dark);
                for (text, background) in [
                    (ColorRole::ON_SURFACE, ColorRole::SURFACE),
                    (
                        ColorRole::ON_SURFACE_VARIANT,
                        ColorRole::SURFACE_CONTAINER_HIGH,
                    ),
                    (ColorRole::ON_PRIMARY, ColorRole::PRIMARY),
                    (
                        ColorRole::ON_SECONDARY_CONTAINER,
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
}
