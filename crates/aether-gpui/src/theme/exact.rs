//! 精确色板保留原色样，白字与浅底冲突时只调整文字承载面。
use super::*;

fn color(value: Rgba) -> Color {
    Color {
        r: value.r,
        g: value.g,
        b: value.b,
        a: value.a,
    }
}

// 快照按 8 位通道存储，首次显示也使用同一精度，避免保存后颜色漂移。
fn snapshot_blend(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    let value = theme::blend(from, to, amount);
    let byte = |v: f32| (v * 255.).round() / 255.;
    Rgba {
        r: byte(value.r),
        g: byte(value.g),
        b: byte(value.b),
        a: byte(value.a),
    }
}

pub(super) fn ensure_readable_surfaces(tokens: &mut WorkbenchTokens) {
    let white = gpui_kit::rgb(0xffffff);
    if tokens.text != white
        || tokens.secondary != white
        || tokens.hover_fg != white
        || tokens.selected_fg != white
        || color(white).contrast(color(tokens.app)) >= 4.5
    {
        return;
    }
    // 快照已保存实际阅读面时直接复用，避免反复叠加遮罩。
    if color(white).contrast(color(tokens.panel)) < 4.5 {
        let tint = theme::blend(tokens.app, tokens.selected_bg, 0.65);
        tokens.panel = snapshot_blend(tint, gpui_kit::rgb(0), 0.48);
        tokens.hover_bg = snapshot_blend(tokens.panel, white, 0.10);
        tokens.search = snapshot_blend(tokens.panel, white, 0.05);
        tokens.icon = tokens.app;
        tokens.border = tokens.app;
        if color(white).contrast(color(tokens.selected_bg)) < 4.5 {
            tokens.selected_bg = snapshot_blend(tokens.selected_bg, gpui_kit::rgb(0), 0.15);
        }
    }
    tokens.workspace = theme::blend(tokens.panel, gpui_kit::rgb(0), 0.18);
}

pub(super) fn scheme(mut scheme: Scheme, settings: &Settings) -> Scheme {
    let tokens = resolve_with(settings, |role| theme::rgba(scheme.get(role)));
    let surface = color(tokens.panel);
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
