use super::*;
use crate::i18n::Language;
use gpui_kit::test::TestWindowExt as _;
use theme_menus::{bounds, reveal_palette, saved};

fn background_samples(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<[[u8; 4]; 2]> {
    handle.update(cx, |_, window, cx| -> Result<_> {
        window.render_frame(cx);
        let image = window.render_to_image()?;
        let viewport = window.viewport_size();
        let scale_x = image.width() as f32 / f32::from(viewport.width);
        let scale_y = image.height() as f32 / f32::from(viewport.height);
        // 工作台左侧 12dp 留白没有内容面板，直接观察实际 app 背景。
        Ok([px(64.), viewport.height - px(16.)].map(|y| {
            image
                .get_pixel((4. * scale_x) as u32, (f32::from(y) * scale_y) as u32)
                .0
        }))
    })?
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    theme_menus::install_fixture(handle, entity, cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("language", "en".into(), cx);
        this.set_setting("accentColor", "#4ADE80".into(), cx);
    });
    saved(handle, entity, cx).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.language
            == Language::English)?,
        "the compact palette layout is not using English"
    );
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    click(handle, "settings", cx)?;
    click(handle, ("settings-section", 0usize), cx)?;
    for (mode, index) in [("light", 1usize), ("dark", 2usize)] {
        category_settings::reveal_setting(handle, 0, ("appearance-mode", index), cx)?;
        click(handle, ("appearance-mode", index), cx)?;
        saved(handle, entity, cx).await?;
        reveal_palette(handle, entity, 0, cx).await?;
        let scroll = super::super::SETTINGS_SCROLLS
            .with(|all| all.borrow().get(&(handle.window_id(), 0usize)).cloned())
            .context("appearance settings did not publish its scroll handle")?;
        let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
        let content = scroll.bounds();
        let navigation = bounds(handle, "settings-navigation")?;
        ensure!(
            content.left() >= navigation.right()
                && content.right() <= viewport.width
                && scroll.max_offset().x <= px(1.),
            "{mode}: English settings require horizontal scrolling at 900x600"
        );
        let mut cards = Vec::new();
        let package = theme_menus::package();
        for (index, palette) in package.contributes.palettes.iter().enumerate() {
            let card = bounds(handle, theme_menus::palette_id(index))?;
            ensure!(
                card.left() >= content.left()
                    && card.right() <= content.right()
                    && card.size.width >= px(180.)
                    && card.size.height >= px(100.),
                "{mode}: palette {index} overflows or collapses: {card:?}"
            );
            for part in ["app", "panel", "selected", "accent"] {
                let area = bounds(
                    handle,
                    format!("theme-preview-{part}:{}:{}", package.id, palette.id),
                )?;
                ensure!(
                    area.left() >= card.left()
                        && area.right() <= card.right()
                        && area.top() >= card.top()
                        && area.bottom() <= card.bottom(),
                    "{mode}: palette {index} clips {part}: {area:?} outside {card:?}"
                );
            }
            for other in &cards {
                ensure!(
                    !card.intersects(other),
                    "{mode}: theme palette cards overlap: {card:?} and {other:?}"
                );
            }
            cards.push(card);
        }
        for category in ["traditional", "contrast", "inspiration"] {
            ensure!(bounds(handle, format!("theme-category:{}:{category}", package.id)).is_ok());
        }
        for index in (0..package.contributes.palettes.len()).step_by(6) {
            category_settings::reveal_setting(handle, 0, theme_menus::palette_id(index), cx)?;
            polish::frames(handle, cx, 10).await?;
            polish::capture(handle, &format!("theme-en-{mode}-900-palettes-{index}"), cx)?;
        }
        category_settings::reveal_setting(handle, 0, "enableGradient", cx)?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| !this
                .settings
                .bool("enableGradient"))?,
            "gradient fixture must begin with a flat background"
        );
        let flat = background_samples(handle, cx)?;
        ensure!(
            flat[0] == flat[1],
            "{mode}: the flat app background is not uniform"
        );
        click(handle, "enableGradient", cx)?;
        saved(handle, entity, cx).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .settings
                .bool("enableGradient"))?,
            "the gradient switch did not save its enabled state"
        );
        let gradient = background_samples(handle, cx)?;
        ensure!(
            gradient[0][..3] != gradient[1][..3],
            "{mode}: enabled gradient still paints the same top and bottom RGB: {gradient:?}"
        );
        polish::capture(handle, &format!("theme-en-{mode}-900-gradient"), cx)?;
        click(handle, "enableGradient", cx)?;
        saved(handle, entity, cx).await?;
        completed.push(if mode == "light" {
            "english-light-900x600-palettes-fit-and-gradient-changes-real-background-pixels"
        } else {
            "english-dark-900x600-palettes-fit-and-gradient-changes-real-background-pixels"
        });
    }
    Ok(())
}
