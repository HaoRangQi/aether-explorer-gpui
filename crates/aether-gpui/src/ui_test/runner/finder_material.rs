//! 用真实材质插件和窗口帧验收自绘皮肤；更换包 ID 后仍必须生效。
use super::*;
use crate::views::glass::{GlassBackend, integration::Slot};
use wallpaper_panel::{configure, solid_matches, wallpaper_visible};

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let directory = PathBuf::from(
        std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR").context("capture directory required")?,
    );
    std::fs::create_dir_all(&directory)?;
    let path = directory.join("wallpaper.png");
    image::RgbaImage::from_fn(1200, 800, |x, _| {
        image::Rgba(if x < 720 {
            [235, 205, 170, 255]
        } else {
            [135, 195, 245, 255]
        })
    })
    .save(&path)?;
    let mut package: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../../../examples/skins/finder-classic.json"
    ))?;
    package["id"] = json!("external.material-test");
    let bytes = serde_json::to_vec(&package)?;
    toolbar_layout::resize_to(handle, 1200., 800., cx).await?;
    configure(
        handle,
        entity,
        &[("mode", json!("light")), ("colorPanelBg", json!("#123456"))],
        cx,
    )
    .await?;
    entity.update(cx, |this, cx| {
        this.change_skins(
            |r| {
                r.install(&bytes)?;
                r.select("external.material-test")
            },
            cx,
        )
    });
    settings_controls::saved(handle, entity, cx).await?;
    configure(
        handle,
        entity,
        &[
            ("showPreviewPanel", json!(false)),
            ("wallpaperEnabled", json!(true)),
            (
                "wallpaperUrl",
                aether_core::Settings::local_path_value(&path).unwrap(),
            ),
            ("wallpaperBlur", json!(0)),
            ("enableLiquidGlass", json!(false)),
        ],
        cx,
    )
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.appearance.id == "external.material-test"));
    wait(handle, entity, cx, "wallpaper loaded", |this| {
        this.assets.wallpaper.is_some()
    })
    .await?;
    polish::frames(handle, cx, 10).await?;
    wallpaper_visible(handle, cx)?;
    completed.push("wallpaper-through-author-palette");
    material_plugins::install_fixture(handle, entity, cx).await?;
    entity.update(cx, |this, cx| {
        this.change_material_plugins(
            |registry| {
                let package = aether_core::material_plugins::MaterialPackage::parse(
                    include_bytes!("../../../../../plugins/materials/toolbar-glass.json"),
                )?;
                registry.install(package, true)
            },
            cx,
        )
    });
    settings_controls::saved(handle, entity, cx).await?;
    configure(
        handle,
        entity,
        &[
            ("liquidGlassSource", json!("wallpaper")),
            ("enableLiquidGlass", json!(true)),
            ("transparency", json!(56)),
            ("liquidGlassRange", json!(78)),
        ],
        cx,
    )
    .await?;
    liquid_glass_port::settle(handle, entity, cx).await?;
    wallpaper_visible(handle, cx)?;
    click(handle, ("view", 1usize), cx)?;
    polish::frames(handle, cx, 16).await?;
    ensure!(entity.read_with(cx, |this, _| this.skin_ui.transparent_panel));
    wallpaper_visible(handle, cx)?;
    click(handle, ("view", 0usize), cx)?;
    for (width, height, sidebar, name) in [
        (1200., 800., true, "wide"),
        (900., 600., false, "compact"),
        (900., 600., true, "compact-open"),
    ] {
        toolbar_layout::resize_to(handle, width, height, cx).await?;
        if name == "compact-open" {
            click(handle, "toggle-navigation", cx)?;
        }
        polish::frames(handle, cx, 4).await?;
        liquid_glass_port::settle(handle, entity, cx).await?;
        let (bar, rail) = entity.read_with(cx, |this, _| {
            let ui = &this.assets.glass_ui;
            (ui.placement(Slot::Toolbar), ui.placement(Slot::Sidebar))
        });
        let (_, bounds, _) = bar.context("missing custom toolbar lens")?;
        ensure!(
            bounds.size == size(px(width), px(if width < 960. { 52. } else { 54. })),
            "{bounds:?}"
        );
        ensure!(rail.is_some() == sidebar, "{name}: {rail:?}");
        if let Some((_, region, _)) = rail {
            ensure!(
                region.size.width == px(204.) && region.top() == bounds.bottom(),
                "{region:?}"
            );
        }
        polish::capture(handle, &format!("finder-{name}"), cx)?;
    }
    completed.push("custom-glass-tracks-toolbar-and-collapsible-rail");
    #[cfg(feature = "toolbar-glass")]
    {
        let (count, bytes) = cx.update(|_| gpui_apple::backdrop_glass::residency());
        ensure!(
            count == 2 && bytes > 0,
            "missing toolbar backdrops: {count}, {bytes}"
        );
        completed.push("actions-and-views-use-toolbar-material");
    }
    configure(
        handle,
        entity,
        &[("mode", json!("dark")), ("wallpaperBlur", json!(50))],
        cx,
    )
    .await?;
    liquid_glass_port::settle(handle, entity, cx).await?;
    let alpha = entity.read_with(cx, |this, _| this.panel_background().a);
    ensure!(
        (alpha - 0.28).abs() < 0.001,
        "unexpected panel tint {alpha}"
    );
    wallpaper_visible(handle, cx)?;
    completed.push("dark-glass-respects-blur-and-opacity");
    configure(handle, entity, &[("wallpaperEnabled", json!(false))], cx).await?;
    ensure!(!entity.read_with(cx, |this, _| this.skin_ui.transparent_panel));
    solid_matches(
        handle,
        inspect(handle, entity, cx, |this, _, _| this.panel_background())?,
        cx,
    )?;
    configure(handle, entity, &[("wallpaperEnabled", json!(true))], cx).await?;
    liquid_glass_port::settle(handle, entity, cx).await?;
    wallpaper_visible(handle, cx)?;
    completed.push("reenabling-wallpaper-restores-lenses");
    configure(
        handle,
        entity,
        &[
            ("liquidGlassSource", json!("native")),
            ("transparency", json!(0)),
        ],
        cx,
    )
    .await?;
    let decision = entity.read_with(cx, |this, _| this.glass_decision());
    ensure!(decision.requested == GlassBackend::Native);
    match decision.effective {
        GlassBackend::Native => {
            ensure!(entity.read_with(cx, |this, _| this.workspace_background().a == 0.));
            completed.push("native-applied");
        }
        _ => {
            solid_matches(
                handle,
                inspect(handle, entity, cx, |this, _, _| this.panel_background())?,
                cx,
            )?;
            completed.push("native-solid-fallback");
        }
    }
    configure(
        handle,
        entity,
        &[
            ("enableLiquidGlass", json!(false)),
            ("colorPanelBg", json!("#123456")),
            ("wallpaperEnabled", json!(true)),
        ],
        cx,
    )
    .await?;
    solid_matches(handle, rgb(0x123456), cx)?;
    ensure!(!entity.read_with(cx, |this, _| this.skin_ui.transparent_panel));
    completed.push("explicit-panel-restored");
    Ok(())
}
