use super::*;
use aether_core::material_plugins::{SurfaceColor, SurfaceStyle, ToolbarPalette, ToolbarStyle};

impl Explorer {
    pub(in crate::views) fn toolbar_palette(&self) -> Option<&ToolbarPalette> {
        self.toolbar_style().map(palette)
    }

    pub(in crate::views) fn skin_actions_surface(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let base = div().absolute().inset_0().rounded_full();
        let Some(palette) = self.toolbar_palette() else {
            return base.bg(theme::tokens().block).into_any_element();
        };
        #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
        if self.toolbar_backdrop("toolbar-actions-glass", window, cx) {
            return self.toolbar_backdrop_layer(
                "toolbar-actions-glass",
                &palette.container,
                window,
                cx,
            );
        }
        #[cfg(not(all(feature = "toolbar-glass", target_os = "macos")))]
        let _ = (window, cx);
        surface(base, &palette.container).into_any_element()
    }

    pub(crate) fn toolbar_style(&self) -> Option<&ToolbarStyle> {
        if !self.transparent_surfaces_allowed() {
            return None;
        }
        self.assets.materials.toolbar_style()
    }

    pub(super) fn toolbar_backdrop(
        &self,
        id: &'static str,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
        {
            self.toolbar_style()
                .is_some_and(|style| style.backdrop_refraction)
                && crate::glass_pilot::available(id, window, cx)
        }
        #[cfg(not(all(feature = "toolbar-glass", target_os = "macos")))]
        {
            let _ = (id, window, cx);
            false
        }
    }

    #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
    pub(super) fn toolbar_backdrop_layer(
        &self,
        id: &'static str,
        style: &SurfaceStyle,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        crate::glass_pilot::underlay_with_fallback(
            id,
            true,
            gpui_kit_material::theme::is_dark(),
            background(style),
            window,
            cx,
        )
    }
}

pub(super) fn palette(style: &ToolbarStyle) -> &ToolbarPalette {
    if gpui_kit_material::theme::is_dark() {
        &style.dark
    } else {
        &style.light
    }
}

fn paint(value: &SurfaceColor) -> Rgba {
    let base = match value.color.as_str() {
        "block" => theme::tokens().block,
        "shadow" => color(ColorRole::SHADOW),
        "primary" => color(ColorRole::PRIMARY),
        hex => rgb(theme::parse_hex(hex).expect("validated material color")),
    };
    base.alpha(1.)
        .blend(rgb(0xffffff).alpha(f32::from(value.lighten) / 100.))
        .alpha(f32::from(value.opacity) / 100.)
}

#[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
fn background(style: &SurfaceStyle) -> Background {
    linear_gradient(
        180.,
        linear_color_stop(paint(&style.top), 0.),
        linear_color_stop(paint(&style.bottom), 1.),
    )
}

// 只开放绘制属性，布局、事件和键盘焦点仍由原控件处理。
pub(super) fn surface<T: Styled>(element: T, style: &SurfaceStyle) -> T {
    let shadows = style
        .shadows
        .iter()
        .map(|s| {
            let shadow = BoxShadow::new(px(0.), px(f32::from(s.y)), paint(&s.paint).into())
                .blur_radius(px(f32::from(s.blur)))
                .spread_radius(px(f32::from(s.spread)));
            if s.inset { shadow.inset() } else { shadow }
        })
        .collect::<Vec<_>>();
    element
        .rounded(px(f32::from(style.radius)))
        .bg(linear_gradient(
            180.,
            linear_color_stop(paint(&style.top), 0.),
            linear_color_stop(paint(&style.bottom), 1.),
        ))
        .shadow(shadows)
}

pub(super) fn button(button: AnyElement, style: &SurfaceStyle) -> AnyElement {
    surface(div().flex().flex_shrink_0(), style)
        .child(button)
        .into_any_element()
}
