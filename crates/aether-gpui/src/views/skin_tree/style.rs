//! 同一份样式用于实体节点、交互态和缩略图。
use super::*;
use aether_core::skin_plugins::{
    canvas::{Fill, Length, Overflow, Shadow, Style},
    templates::{Align, Justify},
};

#[derive(Clone, Copy)]
pub(crate) struct Paint {
    pub tokens: theme::WorkbenchTokens,
    pub scale: f32,
    pub navigation: Option<theme::WorkbenchTokens>,
    pub inspector: Option<theme::WorkbenchTokens>,
}
impl Paint {
    pub fn color(self, value: &str) -> Rgba {
        let t = self.tokens;
        match value {
            "$navigation" => self.navigation.unwrap_or(t).block,
            "$navigationText" => self.navigation.unwrap_or(t).text,
            "$inspector" => self.inspector.unwrap_or(t).panel,
            "$panel" => t.panel,
            "$block" => t.block,
            "$workspace" => t.workspace,
            "$text" => t.text,
            "$muted" => t.secondary,
            "$border" => t.border,
            "$selected" => t.selected_bg,
            "$selectedText" => t.selected_fg,
            "$accent" => t.active_icon,
            "transparent" => rgba(0),
            _ => rgb(theme::parse_hex(value).expect("validated canvas color")),
        }
    }
    pub fn apply<T: Styled>(self, mut d: T, s: &Style) -> T {
        let dim = |v: u16| px(f32::from(v) * self.scale);
        macro_rules! dp {
            ($field:ident, $method:ident) => {
                if let Some(value) = s.$field {
                    d = d.$method(dim(value.into()));
                }
            };
        }
        if let Some(width) = s.width {
            d = match width {
                Length::Dp(v) => d.w(dim(v)),
                Length::Mode(Fill::Fill) => d.w_full(),
                Length::Mode(Fill::Auto) => d.w_auto(),
            };
        }
        if let Some(height) = s.height {
            d = match height {
                Length::Dp(v) => d.h(dim(v)),
                Length::Mode(Fill::Fill) => d.h_full(),
                Length::Mode(Fill::Auto) => d.h_auto(),
            };
        }
        dp!(min_width, min_w);
        dp!(max_width, max_w);
        dp!(min_height, min_h);
        dp!(max_height, max_h);
        dp!(gap, gap);
        dp!(padding, p);
        dp!(margin, m);
        dp!(radius, rounded);
        dp!(border, border);
        dp!(padding_left, pl);
        dp!(padding_right, pr);
        dp!(padding_top, pt);
        dp!(padding_bottom, pb);
        if let Some(v) = s.grow {
            d = d.flex_grow(f32::from(v));
        }
        if let Some(v) = s.shrink {
            d = d.flex_shrink(if v { 1. } else { 0. });
        }
        if let Some(v) = &s.background {
            d = d.bg(self.color(v));
        }
        if let Some(g) = &s.gradient {
            d = d.bg(linear_gradient(
                f32::from(g.angle),
                linear_color_stop(self.color(&g.from), 0.),
                linear_color_stop(self.color(&g.to), 1.),
            ));
        }
        if let Some(v) = &s.foreground {
            d = d.text_color(self.color(v));
        }
        if let Some(v) = &s.border_color {
            d = d.border_color(self.color(v));
        }
        if let Some(v) = s.opacity {
            d = d.opacity(f32::from(v) / 100.);
        }
        if let Some(v) = s.shadow {
            d = match v {
                Shadow::Soft => d.shadow_sm(),
                Shadow::Floating => d.shadow_lg(),
            };
        }
        if let Some(v) = s.font_size {
            d = d.text_size(theme::text_size(f32::from(v) * self.scale));
        }
        if let Some(v) = s.font_weight {
            d = d.font_weight(FontWeight(f32::from(v)));
        }
        if let Some(v) = &s.font_family {
            d = d.font_family(v.clone());
        }
        if let Some(v) = s.absolute {
            d = if v { d.absolute() } else { d.relative() };
        }
        macro_rules! edge {
            ($field:ident) => {
                if let Some(v) = s.$field {
                    d = d.$field(px(f32::from(v) * self.scale));
                }
            };
        }
        edge!(left);
        edge!(right);
        edge!(top);
        edge!(bottom);
        if s.overflow == Some(Overflow::Hidden) {
            d = d.overflow_hidden();
        }
        if let Some(v) = s.align {
            d = match v {
                Align::Auto | Align::Stretch => d.items_stretch(),
                Align::Start => d.items_start(),
                Align::Center => d.items_center(),
                Align::End => d.items_end(),
            };
        }
        if let Some(v) = s.justify {
            d = match v {
                Justify::Start => d.justify_start(),
                Justify::Center => d.justify_center(),
                Justify::End => d.justify_end(),
                Justify::Between => d.justify_between(),
            };
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn canvas_semantic_colors_resolve_their_own_surface_role() {
        let tokens = theme::tokens();
        let navigation = theme::WorkbenchTokens {
            block: rgb(0x234567),
            ..tokens
        };
        let inspector = theme::WorkbenchTokens {
            panel: rgb(0x765432),
            ..tokens
        };
        let paint = Paint {
            tokens,
            scale: 1.,
            navigation: Some(navigation),
            inspector: Some(inspector),
        };
        assert_eq!(paint.color("$navigation"), navigation.block);
        assert_eq!(paint.color("$inspector"), inspector.panel);
        assert_eq!(paint.color("$panel"), tokens.panel);
        let inherited = Paint {
            navigation: None,
            inspector: None,
            ..paint
        };
        assert_eq!(inherited.color("$navigation"), tokens.block);
        assert_eq!(inherited.color("$inspector"), tokens.panel);
    }
}
