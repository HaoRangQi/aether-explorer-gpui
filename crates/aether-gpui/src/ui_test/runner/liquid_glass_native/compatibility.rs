use super::*;

const CASES: [(&str, i64, bool); 3] = [
    ("off-20", 20, false),
    ("off-100", 100, false),
    ("off-wallpaper", 20, true),
];
type BackgroundPixels = [[u8; 4]; 2];

pub(super) struct OffBaseline {
    wallpaper: PathBuf,
    pixels: Vec<BackgroundPixels>,
}

pub(super) async fn baseline(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    original: &NativeSnapshot,
    directory: &Path,
    cx: &mut AsyncApp,
) -> Result<OffBaseline> {
    let wallpaper = directory.join("native-off-wallpaper.png");
    image::RgbaImage::from_pixel(32, 32, image::Rgba([218, 86, 49, 255])).save(&wallpaper)?;
    let pixels = off_cases(
        handle, entity, original, &wallpaper, "baseline", directory, cx,
    )
    .await?;
    ensure!(
        pixels[0] == pixels[1],
        "disabled native material changed pixels with transparency: {pixels:?}"
    );
    clear_wallpaper(handle, entity, cx)?;
    Ok(OffBaseline { wallpaper, pixels })
}

pub(super) async fn restored(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    original: &NativeSnapshot,
    baseline: OffBaseline,
    directory: &Path,
    completed: &mut Vec<&'static str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let actual = off_cases(
        handle,
        entity,
        original,
        &baseline.wallpaper,
        "restored",
        directory,
        cx,
    )
    .await?;
    evidence(
        "off-pixels",
        json!({"cases":CASES,"baseline":baseline.pixels,"restored":actual}),
    )?;
    for (index, expected) in baseline.pixels.iter().enumerate() {
        ensure!(
            actual[index]
                .iter()
                .flatten()
                .zip(expected.iter().flatten())
                .all(|(a, b)| a.abs_diff(*b) <= 1),
            "native transition changed {} pixels: {:?} != {:?}",
            CASES[index].0,
            actual[index],
            expected
        );
    }
    clear_wallpaper(handle, entity, cx)?;
    completed.push("liquid-glass-native-off-opacity-and-wallpaper-final-pixels-preserved");
    Ok(())
}

async fn off_cases(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    original: &NativeSnapshot,
    wallpaper: &Path,
    phase: &str,
    directory: &Path,
    cx: &mut AsyncApp,
) -> Result<Vec<BackgroundPixels>> {
    let mut result = Vec::new();
    for (name, opacity, with_wallpaper) in CASES {
        settings(handle, entity, false, "native", cx)?;
        handle.update(cx, |_, window, cx| {
            entity.update(cx, |this, cx| {
                this.settings.set("enableGradient", false.into()).unwrap();
                this.settings.set("transparency", opacity.into()).unwrap();
                this.settings.set("wallpaperBlur", 0.into()).unwrap();
                this.settings
                    .set(
                        "wallpaperUrl",
                        if with_wallpaper {
                            aether_core::Settings::local_path_value(wallpaper).unwrap()
                        } else {
                            "".into()
                        },
                    )
                    .unwrap();
                this.load_wallpaper(cx);
                window.refresh();
                cx.notify();
            })
        })?;
        let deadline = Instant::now() + Duration::from_secs(4);
        while with_wallpaper
            && !inspect(handle, entity, cx, |this, _, _| {
                this.assets.wallpaper_source().is_some()
            })?
        {
            ensure!(
                Instant::now() < deadline,
                "disabled native wallpaper did not load"
            );
            liquid_glass::native_frames(handle, cx, 1).await?;
        }
        liquid_glass::native_frames(handle, cx, 3).await?;
        let state = snapshot(handle, entity, cx)?;
        ensure!(
            state.effect.is_none()
                && state.opaque == original.original_opaque
                && state.background_restored,
            "{name}: final native window state did not restore: {state:?}"
        );
        let alpha = inspect(handle, entity, cx, |this, _, _| {
            this.workspace_background().a
        })?;
        ensure!(
            (alpha - if with_wallpaper { 0.92 } else { 1.0 }).abs() < 0.001,
            "{name}: original workspace alpha changed"
        );
        let title = format!("{phase}-{name}");
        let pixels = handle.update(cx, |_, window, cx| -> Result<BackgroundPixels> {
            let default_root = gpui_kit::base::Root::update(window, cx, |root, _, _| {
                root.style().background.is_none()
            });
            ensure!(
                default_root,
                "{name}: disabled native material retained a Root background override"
            );
            let image = window.render_to_image()?;
            image.save(directory.join(format!("scene-native-{title}.png")))?;
            let size = window.viewport_size();
            let scale_x = image.width() as f32 / f32::from(size.width);
            let scale_y = image.height() as f32 / f32::from(size.height);
            // 工作台左侧 12dp 留白：与既有主题像素检查观察同一生产背景。
            Ok([64., f32::from(size.height) - 16.].map(|y| {
                image
                    .get_pixel((4. * scale_x) as u32, (y * scale_y) as u32)
                    .0
            }))
        })??;
        ensure!(
            pixels.iter().all(|pixel| pixel[3] == 255),
            "{name}: disabled native scene became transparent"
        );
        evidence(
            &title,
            json!({"window":state,"workspace_alpha":alpha,"pixels":pixels}),
        )?;
        capture(handle, &title, directory, cx).await?;
        result.push(pixels);
    }
    Ok(result)
}

fn clear_wallpaper(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.settings.set("wallpaperUrl", "".into()).unwrap();
            this.load_wallpaper(cx);
            window.refresh();
            cx.notify();
        })
    })?;
    Ok(())
}
