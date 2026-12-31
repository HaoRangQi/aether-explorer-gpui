//! 用真实材质插件和窗口帧验收自绘皮肤；更换包 ID 后仍必须生效。
use super::*;
use crate::views::glass::GlassBackend;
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
        let regions = entity.read_with(cx, |this, _| this.assets.glass_ui.component_lenses());
        ensure!(
            regions.len() == 1 + usize::from(sidebar),
            "{name}: {regions:?}"
        );
        ensure!(
            entity.read_with(cx, |this, _| {
                let snapshot = this.assets.glass.snapshot();
                (0..regions.len()).all(|i| snapshot.frame_index(3 + i).is_some())
            }),
            "{name} missing component texture"
        );
        let (_, bounds, _, _) = regions[0];
        let rail = regions.get(1).copied();
        ensure!(
            bounds.size == size(px(width), px(if width < 960. { 52. } else { 54. })),
            "{bounds:?}"
        );
        ensure!(rail.is_some() == sidebar, "{name}: {rail:?}");
        if let Some((_, region, _, _)) = rail {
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
    if !crate::ui_test::offscreen_materials() {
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
    independent_canvas(handle, entity, completed, cx).await
}

async fn independent_canvas(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    toolbar_layout::resize_to(handle, 1200., 800., cx).await?;
    configure(
        handle,
        entity,
        &[
            ("mode", json!("light")),
            ("colorPanelBg", json!(null)),
            ("wallpaperBlur", json!(0)),
            ("liquidGlassSource", json!("wallpaper")),
            ("enableLiquidGlass", json!(true)),
            ("transparency", json!(56)),
        ],
        cx,
    )
    .await?;
    let bytes = include_bytes!("../../../../../examples/skins/lagoon.json");
    entity.update(cx, |this, cx| {
        this.change_skins(
            |r| {
                r.install(bytes)?;
                r.select("studio.lagoon")
            },
            cx,
        )
    });
    settings_controls::saved(handle, entity, cx).await?;
    for (width, height, count, label) in [
        (1200., 800., 5, "lagoon-wide"),
        (900., 600., 3, "lagoon-compact"),
    ] {
        toolbar_layout::resize_to(handle, width, height, cx).await?;
        polish::frames(handle, cx, 6).await?;
        liquid_glass_port::settle(handle, entity, cx).await?;
        let lenses = entity.read_with(cx, |this, _| this.assets.glass_ui.component_lenses());
        ensure!(lenses.len() == count, "{label}: {lenses:?}");
        let mut paths = std::collections::HashSet::new();
        for (i, (path, bounds, mask, radius)) in lenses.iter().enumerate() {
            ensure!(
                paths.insert(path) && bounds == mask && *radius == 18 && bounds.left() > px(0.),
                "{label}: {lenses:?}"
            );
            ensure!(
                entity.read_with(cx, |this, _| this
                    .assets
                    .glass
                    .snapshot()
                    .frame_index(3 + i)
                    .is_some()),
                "{label}: missing texture {i}"
            );
        }
        ensure!(
            entity.read_with(cx, |this, _| this.skin_ui.transparent_panel
                && this.skin_ui.tabs_on_material
                && this.assets.glass.snapshot().frame_index(2).is_none())
        );
        polish::capture(handle, label, cx)?;
    }
    completed.push("independent-class-and-inline-rounded-panels");
    // 同名组件在滚动容器中反复展开；裁掉的项不消耗预算，部分可见的项保留原始 bounds。
    let mut probe: serde_json::Value = serde_json::from_slice(bytes)?;
    probe["id"] = json!("external.scroll-test");
    probe["contributes"]["skin"]["ui"] = json!({"canvas":true,
    "components":{"stripe":{"type":"element","style":{"material":"glass","height":30,"radius":7,"shrink":false}}},
    "wide":{"body":{"type":"element","layout":"column","style":{"width":"fill","height":"fill"},
    "children":[
        {"type":"element","layout":"column","id":"scroll-test","style":{"overflow":"scrollY","height":270,"shrink":false},
         "children":vec![json!({"type":"use","name":"stripe"});16]},
        {"type":"element","style":{"grow":1},"children":[{"type":"slot","name":"panelSurface"},{"type":"slot","name":"files"}]}
    ]}}});
    let bytes = serde_json::to_vec(&probe)?;
    entity.update(cx, |this, cx| {
        this.change_skins(
            |r| {
                r.install(&bytes)?;
                r.select("external.scroll-test")
            },
            cx,
        )
    });
    settings_controls::saved(handle, entity, cx).await?;
    polish::frames(handle, cx, 6).await?;
    liquid_glass_port::settle(handle, entity, cx).await?;
    let before = entity.read_with(cx, |this, _| this.assets.glass_ui.component_lenses());
    ensure!(before.len() == 8, "unexpected admission: {before:?}");
    entity.update(cx, |this, cx| {
        this.skin_ui.scroll["scroll-test"].set_offset(point(px(0.), px(-45.)));
        cx.notify();
    });
    polish::frames(handle, cx, 6).await?;
    liquid_glass_port::settle(handle, entity, cx).await?;
    let after = entity.read_with(cx, |this, _| this.assets.glass_ui.component_lenses());
    ensure!(
        after.len() == 8
            && after[0].0 == before[1].0
            && after[0].1.top() == px(-15.)
            && after[0].2.top() == px(0.)
            && after[0].2.size.height == px(15.)
            && after[7].0 != before[7].0,
        "scroll: {after:?}"
    );
    ensure!(entity.read_with(cx, |this, _| this.skin_ui.transparent_panel));
    #[cfg(feature = "toolbar-glass")]
    ensure!(
        cx.update(|_| gpui_apple::backdrop_glass::residency()).0 == 0,
        "old controls still resident"
    );
    completed.push("scroll-clipping-stable-paths-budget-and-legacy-panel");
    toolbar_layout::resize_to(handle, 1200., 800., cx).await?;
    configure(
        handle,
        entity,
        &[("liquidGlassAutoContrast", json!(true))],
        cx,
    )
    .await?;
    for (id, source) in [
        ("aether.default", None),
        (
            "new.mulan",
            Some(include_bytes!("../../../../../plugins/skins/mulan.json").as_slice()),
        ),
        (
            "new.qingyu",
            Some(include_bytes!("../../../../../plugins/skins/qingyu.json").as_slice()),
        ),
        (
            "new.yehang",
            Some(include_bytes!("../../../../../plugins/skins/yehang.json").as_slice()),
        ),
        (
            "new.zhuxu",
            Some(include_bytes!("../../../../../plugins/skins/zhuxu.json").as_slice()),
        ),
    ] {
        entity.update(cx, |this, cx| {
            this.change_skins(
                |r| {
                    if let Some(source) = source {
                        r.install(source)?;
                    }
                    r.select(id)
                },
                cx,
            )
        });
        settings_controls::saved(handle, entity, cx).await?;
        polish::frames(handle, cx, 6).await?;
        liquid_glass_port::settle(handle, entity, cx).await?;
        ensure!(
            entity.read_with(cx, |this, _| {
                let count = this.assets.glass_ui.component_lenses().len();
                this.appearance.id == id
                    && this.skin_ui.transparent_panel
                    && if source.is_none() {
                        (0..3).all(|i| this.assets.glass.snapshot().frame_index(i).is_some())
                    } else {
                        count >= 1
                    }
                    && (0..count).all(|i| {
                        let snapshot = this.assets.glass.snapshot();
                        snapshot.frame_index(3 + i).is_some()
                            && snapshot.min_contrasts(3 + i).is_some_and(|values| {
                                values[0].is_some_and(|v| v >= 4.5)
                                    && values[1].is_some_and(|v| v >= 4.5)
                            })
                    })
            }),
            "{id}: missing panel or lens"
        );
        polish::capture(handle, &format!("materials-{id}"), cx)?;
        wallpaper_visible(handle, cx).with_context(|| format!("{id}: wallpaper pixels"))?;
    }
    completed.push("five-bundled-skins-use-materials");
    Ok(())
}
