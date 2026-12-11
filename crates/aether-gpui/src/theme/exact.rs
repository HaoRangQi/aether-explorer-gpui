//! 精确色板不生成新颜色；完整角色从现有颜色快照解析，保存后仍能独立恢复。
use super::*;

pub(super) fn scheme(mut scheme: Scheme, settings: &Settings) -> Scheme {
    let tokens = resolve_with(settings, |role| theme::rgba(scheme.get(role)));
    let color = |value: Rgba| Color {
        r: value.r,
        g: value.g,
        b: value.b,
        a: value.a,
    };
    let surface = color(tokens.app);
    let text = color(tokens.text);
    let primary = color(tokens.icon);
    let secondary = color(tokens.selected_bg);
    let tertiary = color(tokens.active_icon);
    let readable = |background: Color| {
        [
            text,
            surface,
            color(tokens.selected_fg),
            Color::hex(0),
            Color::hex(0xffffff),
        ]
        .into_iter()
        .find(|ink| ink.contrast(background) >= 4.5)
        .unwrap_or(text)
    };
    for role in ColorRole::ALL {
        let value = match role {
            ColorRole::SURFACE
            | ColorRole::SURFACE_DIM
            | ColorRole::SURFACE_BRIGHT
            | ColorRole::SURFACE_CONTAINER_LOWEST
            | ColorRole::SURFACE_CONTAINER_LOW
            | ColorRole::SURFACE_CONTAINER
            | ColorRole::SURFACE_CONTAINER_HIGH
            | ColorRole::SURFACE_CONTAINER_HIGHEST
            | ColorRole::SURFACE_VARIANT
            | ColorRole::INSET
            | ColorRole::ERROR_CONTAINER
            | ColorRole::SUCCESS_BG
            | ColorRole::WARNING_BG => surface,
            ColorRole::ON_SURFACE => text,
            ColorRole::ON_SURFACE_VARIANT | ColorRole::FAINT => color(tokens.secondary),
            ColorRole::OUTLINE => text,
            ColorRole::OUTLINE_VARIANT | ColorRole::CARD_LINE => color(tokens.divider),
            ColorRole::SHADOW | ColorRole::SCRIM => color(tokens.shadow),
            ColorRole::PRIMARY
            | ColorRole::INVERSE_PRIMARY
            | ColorRole::ERROR
            | ColorRole::INFO
            | ColorRole::SUCCESS
            | ColorRole::WARNING
            | ColorRole::ON_ERROR_CONTAINER => primary,
            ColorRole::ON_PRIMARY
            | ColorRole::ON_ERROR
            | ColorRole::ON_INFO
            | ColorRole::ON_SUCCESS
            | ColorRole::ON_WARNING => readable(primary),
            ColorRole::PRIMARY_CONTAINER
            | ColorRole::PRIMARY_FIXED
            | ColorRole::PRIMARY_FIXED_DIM
            | ColorRole::TERTIARY
            | ColorRole::TERTIARY_CONTAINER
            | ColorRole::TERTIARY_FIXED
            | ColorRole::TERTIARY_FIXED_DIM
            | ColorRole::FIND_HIGHLIGHT => tertiary,
            ColorRole::ON_PRIMARY_CONTAINER
            | ColorRole::ON_PRIMARY_FIXED
            | ColorRole::ON_PRIMARY_FIXED_VARIANT
            | ColorRole::ON_TERTIARY
            | ColorRole::ON_TERTIARY_CONTAINER
            | ColorRole::ON_TERTIARY_FIXED
            | ColorRole::ON_TERTIARY_FIXED_VARIANT => readable(tertiary),
            ColorRole::SECONDARY
            | ColorRole::SECONDARY_CONTAINER
            | ColorRole::SECONDARY_FIXED
            | ColorRole::SECONDARY_FIXED_DIM
            | ColorRole::SELECTION
            | ColorRole::READING_SELECTION
            | ColorRole::FIND_CURRENT
            | ColorRole::FIND_CURRENT_LINE
            | ColorRole::INVERSE_SURFACE => secondary,
            ColorRole::ON_SECONDARY
            | ColorRole::ON_SECONDARY_CONTAINER
            | ColorRole::ON_SECONDARY_FIXED
            | ColorRole::ON_SECONDARY_FIXED_VARIANT
            | ColorRole::INVERSE_ON_SURFACE => color(tokens.selected_fg),
            ColorRole::TINT_ORANGE
            | ColorRole::TINT_BLUE
            | ColorRole::TINT_TEAL
            | ColorRole::TINT_AMBER
            | ColorRole::TINT_GREEN
            | ColorRole::TINT_PINK
            | ColorRole::TINT_PURPLE => tertiary,
            ColorRole::ON_TINT_ORANGE
            | ColorRole::ON_TINT_BLUE
            | ColorRole::ON_TINT_TEAL
            | ColorRole::ON_TINT_AMBER
            | ColorRole::ON_TINT_GREEN
            | ColorRole::ON_TINT_PINK
            | ColorRole::ON_TINT_PURPLE => readable(tertiary),
        };
        scheme = scheme.with_role(*role, value);
    }
    scheme
}
