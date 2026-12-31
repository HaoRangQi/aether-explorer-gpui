use super::*;
use crate::state::projection::{format_date, format_size};
use gpui_kit::test::TestWindowExt as _;
use std::io::Write as _;

const STRIPES: [[u8; 3]; 3] = [[220, 60, 60], [60, 170, 120], [60, 110, 210]];
const LOWER_STRIPES: [[u8; 3]; 3] = [[130, 60, 190], [210, 140, 45], [40, 150, 170]];

fn bitmap(path: &Path, width: u32, height: u32) -> Result<()> {
    // 标准 24-bit BMP，不增加图像依赖；经生产 Quick Look 路径生成真实预览。
    let stride = (width * 3 + 3) & !3;
    let payload = stride * height;
    let mut header = [0u8; 54];
    header[..2].copy_from_slice(b"BM");
    header[2..6].copy_from_slice(&(54 + payload).to_le_bytes());
    header[10..14].copy_from_slice(&54u32.to_le_bytes());
    header[14..18].copy_from_slice(&40u32.to_le_bytes());
    header[18..22].copy_from_slice(&width.to_le_bytes());
    header[22..26].copy_from_slice(&height.to_le_bytes());
    header[26..28].copy_from_slice(&1u16.to_le_bytes());
    header[28..30].copy_from_slice(&24u16.to_le_bytes());
    header[34..38].copy_from_slice(&payload.to_le_bytes());
    let mut output = std::io::BufWriter::new(std::fs::File::create(path)?);
    output.write_all(&header)?;
    let mut row = vec![0u8; stride as usize];
    for y in 0..height {
        // BMP 按自下而上的顺序存储；上下半不同颜色可区分顶部裁切与纵向拉伸。
        let stripes = if y < height / 2 {
            LOWER_STRIPES
        } else {
            STRIPES
        };
        for x in 0..width {
            let [red, green, blue] = stripes[(x * 3 / width) as usize];
            row[x as usize * 3..x as usize * 3 + 3].copy_from_slice(&[blue, green, red]);
        }
        output.write_all(&row)?;
    }
    output.flush()?;
    Ok(())
}

fn image_pixels(
    handle: AnyWindowHandle,
    bounds: Bounds<Pixels>,
    aspect: f32,
    cx: &mut AsyncApp,
) -> Result<()> {
    let full_preview = settings_controls::bounds(handle, "preview-full-image")?;
    handle.update(cx, |_, window, cx| -> Result<()> {
        window.render_frame(cx);
        let image = window.render_to_image()?;
        let scale = window.scale_factor();
        let painted_width = f32::from(bounds.size.width);
        let natural_height = painted_width / aspect;
        let left = f32::from(bounds.left());
        for relative_y in [0.1, 0.75] {
            let offset_y = f32::from(bounds.size.height) * relative_y;
            let stripes = if offset_y / natural_height < 0.5 {
                STRIPES
            } else {
                LOWER_STRIPES
            };
            let mut sampled = 0;
            for (index, expected) in stripes.into_iter().enumerate() {
                let position = point(
                    px(left + painted_width * (index as f32 + 0.5) / 3.),
                    bounds.top() + px(offset_y),
                );
                if full_preview.contains(&position) {
                    continue;
                }
                let x = (f32::from(position.x) * scale) as u32;
                let y = (f32::from(position.y) * scale) as u32;
                ensure!(x < image.width() && y < image.height(), "preview pixel is offscreen");
                let actual = image.get_pixel(x, y).0;
                ensure!(
                    actual[..3]
                        .iter()
                        .zip(expected)
                        .all(|(actual, expected)| actual.abs_diff(expected) <= 18),
                    "preview did not paint a full-width image with natural top crop: stripe={index}, relative_y={relative_y}, actual={actual:?}, expected={expected:?}, bounds={bounds:?}"
                );
                sampled += 1;
            }
            ensure!(
                sampled >= if relative_y < 0.5 { 3 } else { 1 },
                "full preview control concealed the full-width pixel evidence: relative_y={relative_y}, sampled={sampled}"
            );
        }
        Ok(())
    })?
}

async fn image_ready(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    name: &str,
    aspect: f32,
    cx: &mut AsyncApp,
) -> Result<Bounds<Pixels>> {
    row(handle, entity, name, Modifiers::default(), 1, cx)?;
    if !inspect(handle, entity, cx, |this, _, _| this.show_preview)? {
        key(handle, "cmd-i", cx)?;
    }
    // 缩略图命中缓存时也要等本次选区的元数据完成，再检查布局并截取证据。
    wait_for_field(handle, "preview-copy-dimensions", cx).await?;
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        polish::frames(handle, cx, 3).await?;
        let image = settings_controls::bounds(handle, "preview-image")?;
        let viewport = settings_controls::bounds(handle, "preview-scroll")?;
        let maximum_height = (f32::from(viewport.size.height)
            - f32::from(crate::theme::text_size(120.)))
        .max(f32::from(crate::theme::text_size(64.)))
        .min(f32::from(viewport.size.height) - 4.)
        .min(420.);
        let expected_height = (f32::from(image.size.width) / aspect).min(maximum_height);
        let pixels = image_pixels(handle, image, aspect, cx);
        if (f32::from(image.size.height) - expected_height).abs() <= 2. && pixels.is_ok() {
            let panel = settings_controls::bounds(handle, "preview-panel")?;
            ensure!(
                image.left() >= panel.left()
                    && image.right() <= panel.right()
                    && image.left() - panel.left() <= px(16.)
                    && panel.right() - image.right() <= px(16.),
                "image left unnecessary horizontal margins: image={image:?}, panel={panel:?}"
            );
            let name = settings_controls::bounds(handle, "preview-name")?;
            let full_preview = settings_controls::bounds(handle, "preview-full-image")?;
            if name.bottom() > image.top() {
                polish::capture(handle, "preview-height-failure", cx)?;
            }
            ensure!(
                image.top() >= viewport.top()
                    && image.bottom() <= viewport.bottom()
                    && name.top() >= panel.top()
                    && name.bottom() <= viewport.top()
                    && full_preview.top() >= image.top()
                    && full_preview.bottom() <= image.bottom(),
                "preview hid its image, pinned filename or full-preview action: image={image:?}, name={name:?}, full_preview={full_preview:?}, viewport={viewport:?}"
            );
            return Ok(image);
        }
        if Instant::now() >= deadline {
            polish::capture(handle, "preview-image-failure", cx)?;
            anyhow::bail!(
                "preview thumbnail did not settle at full width with bounded top crop: image={image:?}, viewport={viewport:?}, expected_height={expected_height}, pixels={pixels:?}"
            );
        }
    }
}

async fn full_preview(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for id in ["preview-open-image", "preview-full-image"] {
        if id == "preview-open-image" {
            let bounds = settings_controls::bounds(handle, id)?;
            let position = point(
                bounds.left() + bounds.size.width / 6.,
                bounds.top() + px(8.),
            );
            ensure!(
                !settings_controls::bounds(handle, "preview-full-image")?.contains(&position),
                "image activation point overlapped the full-preview button"
            );
            pointer(handle, position, Modifiers::default(), 1, cx)?;
        } else {
            click(handle, id, cx)?;
        }
        polish::frames(handle, cx, 20).await?;
        let mut session = handle
            .update(cx, |_, _, cx| {
                entity.update(cx, |this, _| this.quick_look_session.take())
            })?
            .with_context(|| format!("{id} did not open the native full preview"))?;
        ensure!(session.is_open()?, "{id} native full preview exited early");
        session.close()?;
        handle.update(cx, |_, window, cx| {
            cx.activate(true);
            window.activate_window();
        })?;
        polish::frames(handle, cx, 20).await?;
    }
    Ok(())
}

async fn reveal(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    id: &str,
    cx: &mut AsyncApp,
) -> Result<()> {
    // 前一次复制的提示已完成断言；先关闭真实遮挡，不用固定 80px 虚构可用视口。
    if inspect(handle, entity, cx, |this, _, _| {
        this.notice.current.is_some()
    })? {
        click(handle, "dismiss-notice", cx)?;
    }
    for _ in 0..6 {
        polish::frames(handle, cx, 2).await?;
        let target = settings_controls::bounds(handle, id.to_owned())?;
        if id == "preview-copy-name" {
            let panel = settings_controls::bounds(handle, "preview-panel")?;
            ensure!(
                target.top() >= panel.top() && target.bottom() <= panel.bottom(),
                "pinned name copy control escaped the inspector"
            );
            return Ok(());
        }
        let viewport = inspect(handle, entity, cx, |this, _, _| {
            this.assets.preview_scroll.bounds()
        })?;
        let visible_top = viewport.top() + px(4.);
        let visible_bottom = viewport.bottom() - px(4.);
        if target.top() >= visible_top && target.bottom() <= visible_bottom {
            return Ok(());
        }
        // 避开接管鼠标的原生播放器视图，在预览内容的 12 px 左内边距内滚动。
        let target_y = (visible_top + visible_bottom) / 2.;
        zoom::scroll(
            handle,
            point(viewport.left() + px(6.), viewport.center().y),
            ScrollDelta::Pixels(point(px(0.), target_y - target.center().y)),
            false,
            cx,
        )?;
    }
    polish::capture(handle, "preview-reveal-failure", cx)?;
    anyhow::bail!("could not reveal preview control {id}")
}

async fn check_action_order(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let before = settings_controls::bounds(handle, "preview-primary-actions")?;
    let viewport = settings_controls::bounds(handle, "preview-scroll")?;
    reveal(handle, entity, "preview-primary-actions", cx).await?;
    let details = settings_controls::bounds(handle, "preview-details")?;
    let actions = settings_controls::bounds(handle, "preview-primary-actions")?;
    let copy = settings_controls::bounds(handle, "inspector-copy-to")?;
    ensure!(
        details.bottom() <= actions.top()
            && actions.bottom() <= copy.top() + px(1.)
            && (before.bottom() <= viewport.bottom() || actions.top() < before.top()),
        "inspector actions should scroll between metadata and copy: {details:?} / {actions:?} / {copy:?}"
    );
    Ok(())
}

async fn image_details(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let entry = inspect(handle, entity, cx, |this, _, _| {
        this.selected().into_iter().next()
    })?
    .context("preview has no selected entry")?;
    let expected = [
        ("name", "名称", entry.display_name),
        ("size", "大小", format_size(entry.size_bytes)),
        ("allocated", "占用空间", format_size(entry.allocated_bytes)),
        ("dimensions", "尺寸", "800 × 500 px".into()),
        ("permissions", "权限位", {
            use std::os::unix::fs::PermissionsExt;
            format!(
                "{:04o}",
                entry.path.metadata()?.permissions().mode() & 0o7777
            )
        }),
        ("modified", "修改时间", format_date(entry.modified)),
        ("created", "创建时间", format_date(entry.created)),
        ("added", "添加时间", format_date(entry.added)),
        ("opened", "上次打开", format_date(entry.last_opened)),
        ("path", "路径", entry.path.display().to_string()),
    ];
    copy_fields(handle, entity, expected, cx).await?;
    polish::capture(handle, "preview-copy-path-feedback", cx)
}

async fn copy_fields(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    expected: impl IntoIterator<Item = (&'static str, &'static str, String)>,
    cx: &mut AsyncApp,
) -> Result<()> {
    for (field, label, value) in expected {
        let id = format!("preview-copy-{field}");
        reveal(handle, entity, &id, cx).await?;
        let tree = handle
            .update(cx, |_, window, _| window.debug_a11y_tree_json())?
            .context("preview requires GPUI_A11Y_ACTIVE=1")?;
        let tree: serde_json::Value = serde_json::from_str(&tree)?;
        ensure!(
            tree["nodes"]
                .as_object()
                .context("AX nodes")?
                .values()
                .any(|node| {
                    node["element_id"] == format!("Name(\"{id}\")")
                        && node["aria"]["label"] == format!("复制{label}")
                }),
            "copy control has no accessible field label: {id}"
        );
        let before = inspect(handle, entity, cx, |this, _, _| {
            this.native_clipboard.borrow().read_text()
        })??;
        click(handle, id, cx)?;
        let actual = inspect(handle, entity, cx, |this, _, _| {
            this.native_clipboard.borrow().read_text()
        })??;
        if value == "—" {
            ensure!(actual == before, "missing {field} copied a placeholder");
        } else {
            ensure!(
                actual.as_deref() == Some(value.as_str()),
                "copy {field} lost or truncated the actual value: actual={actual:?}, expected={value:?}"
            );
            ensure!(
                inspect(handle, entity, cx, |this, _, _| {
                    this.notice
                        .current
                        .as_ref()
                        .is_some_and(|notice| notice.message == format!("{label}已复制"))
                })?,
                "copy {field} did not show success feedback"
            );
        }
    }
    Ok(())
}

async fn wait_for_field(handle: AnyWindowHandle, id: &str, cx: &mut AsyncApp) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(8);
    while !plugin_rows::present(handle, id, cx)? {
        ensure!(
            Instant::now() < deadline,
            "preview metadata field did not appear: {id}"
        );
        polish::frames(handle, cx, 2).await?;
    }
    Ok(())
}

async fn video_details(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    cx: &mut AsyncApp,
) -> Result<()> {
    row(
        handle,
        entity,
        "tiny-rotated.mp4",
        Modifiers::default(),
        1,
        cx,
    )?;
    wait_for_field(handle, "preview-copy-duration", cx).await?;
    let viewport = settings_controls::bounds(handle, "preview-scroll")?;
    for id in ["preview-copy-dimensions", "preview-copy-duration"] {
        let bounds = settings_controls::bounds(handle, id)?;
        ensure!(
            bounds.top() >= viewport.top() && bounds.bottom() <= viewport.bottom(),
            "video details should fit under the player: {id}={bounds:?}, viewport={viewport:?}"
        );
    }
    copy_fields(
        handle,
        entity,
        [
            ("dimensions", "尺寸", "18 × 32 px".into()),
            ("duration", "时长", "0:01".into()),
        ],
        cx,
    )
    .await?;
    click(handle, "dismiss-notice", cx)?;
    polish::capture(handle, "preview-video-duration", cx)?;
    // 快速跨选区再切回，确保旧媒体的迟到结果不能覆盖新图片。
    for name in ["landscape.bmp", "portrait.bmp"] {
        row(handle, entity, name, Modifiers::default(), 1, cx)?;
        ensure!(
            !plugin_rows::present(handle, "preview-copy-duration", cx)?,
            "image retained the prior video duration"
        );
    }
    Ok(())
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "preview fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let directory = root.join("preview-fixture-with-a-long-but-readable-location");
    std::fs::create_dir(&directory)?;
    bitmap(&directory.join("landscape.bmp"), 800, 500)?;
    bitmap(&directory.join("portrait.bmp"), 128, 2048)?;
    std::fs::create_dir(directory.join("Work"))?;
    std::fs::write(
        directory.join("sample.rs"),
        "fn main() {\n    // 预览样例\n    let count = 42;\n    let title = \"Aether\";\n}\n",
    )?;
    std::fs::write(
        directory.join("tiny-rotated.mp4"),
        crate::views::preview::PreviewDetails::TEST_CLIP,
    )?;
    handle.update(cx, |_, window, cx| {
        window.resize(size(px(1200.), px(800.)));
        cx.activate(true);
        window.activate_window();
        entity.update(cx, |this, cx| {
            this.language = crate::i18n::Language::Chinese;
            this.navigate(aether_core::Location::Local(directory.clone()), window, cx);
        });
    })?;
    wait(handle, entity, cx, "preview fixture directory", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this
                .tab()
                .pane()
                .entries
                .iter()
                .any(|entry| entry.display_name == "portrait.bmp")
    })
    .await?;
    key(handle, "cmd-1", cx)?;
    for (width, height, mode) in [
        (1200., 800., "light"),
        (900., 600., "light"),
        (1200., 800., "dark"),
        (900., 600., "dark"),
    ] {
        handle.update(cx, |_, window, cx| {
            window.resize(size(px(width), px(height)));
            entity.update(cx, |this, cx| {
                this.settings.set("mode", json!(mode)).unwrap();
                this.apply_theme(cx);
            });
        })?;
        polish::frames(handle, cx, 24).await?;
        row(handle, entity, "sample.rs", Modifiers::default(), 1, cx)?;
        if !entity.read_with(cx, |this, _| this.show_preview) {
            key(handle, "cmd-i", cx)?;
        }
        wait_for_field(handle, "preview-text", cx).await?;
        ensure!(entity.read_with(cx, |this, _| {
            this.preview_text
                .as_deref()
                .is_some_and(|s| s.contains("预览样例"))
        }));
        ensure!(
            plugin_rows::present(handle, "tree-sidebar", cx)? == (width >= 1200.),
            "sidebar did not adapt to preview width"
        );
        polish::capture(handle, &format!("preview-source-{mode}-{width:.0}"), cx)?;
        let landscape = image_ready(handle, entity, "landscape.bmp", 1.6, cx).await?;
        ensure!(
            landscape.size.height <= landscape.size.width / 1.6 + px(2.),
            "landscape preview kept a square frame: {landscape:?}"
        );
        let name = settings_controls::bounds(handle, "preview-name")?;
        ensure!(
            name.bottom() <= landscape.top(),
            "inspector filename must stay pinned above the scrolling image"
        );
        let size = settings_controls::bounds(handle, "preview-detail-size")?;
        let modified = settings_controls::bounds(handle, "preview-detail-modified")?;
        ensure!(
            size.size.height <= px(36.) && modified.top() - size.top() <= px(76.),
            "preview metadata rows are too sparse: size={size:?}, modified={modified:?}"
        );
        polish::capture(handle, &format!("preview-landscape-{mode}-{width:.0}"), cx)?;
        check_action_order(handle, entity, cx).await?;
        polish::capture(handle, &format!("preview-actions-{mode}-{width:.0}"), cx)?;
        let portrait = image_ready(handle, entity, "portrait.bmp", 1. / 16., cx).await?;
        ensure!(
            portrait.size.height <= px(420.)
                && portrait.bottom()
                    < settings_controls::bounds(handle, "preview-scroll")?.bottom() - px(48.),
            "portrait preview pushed details beyond the viewport: {portrait:?}"
        );
        polish::capture(handle, &format!("preview-portrait-{mode}-{width:.0}"), cx)?;
    }
    completed.push(
        "preview-landscape-and-portrait-fill-panel-width-with-bounded-natural-top-crop-at-wide-narrow-light-dark",
    );
    full_preview(handle, entity, cx).await?;
    completed.push("preview-image-and-full-preview-button-open-the-complete-native-quick-look");
    row(handle, entity, "Work", Modifiers::default(), 1, cx)?;
    polish::frames(handle, cx, 8).await?;
    check_action_order(handle, entity, cx).await?;
    polish::capture(handle, "preview-folder-900", cx)?;
    completed.push("folder-and-image-actions-scroll-between-details-and-copy");
    video_details(handle, entity, cx).await?;
    completed.push(
        "native-rotated-video-dimensions-and-duration-copy-without-leaking-to-the-next-selection",
    );
    image_ready(handle, entity, "landscape.bmp", 1.6, cx).await?;
    ensure!(!plugin_rows::present(handle, "preview-copy-duration", cx)?);
    image_details(handle, entity, cx).await?;
    completed.push("preview-name-path-size-and-available-dates-copy-full-values-with-accessible-controls-and-feedback");
    completed.push("preview-details-remain-compact-and-copy-controls-work-after-real-scrolling");
    if inspect(handle, entity, cx, |this, _, _| {
        this.notice.current.is_some()
    })? {
        click(handle, "dismiss-notice", cx)?;
        polish::frames(handle, cx, 2).await?;
        ensure!(
            inspect(handle, entity, cx, |this, _, _| this
                .notice
                .current
                .is_none())?,
            "copy feedback did not close before the large-type layout capture"
        );
    }
    let baseline_name_height = settings_controls::bounds(handle, "preview-name")?
        .size
        .height;
    entity.update(cx, |this, cx| {
        this.settings.set("fontSize", json!(20.)).unwrap();
        this.settings.set("fontWeight", json!(700.)).unwrap();
        this.apply_theme(cx);
    });
    image_ready(handle, entity, "portrait.bmp", 1. / 16., cx).await?;
    ensure!(
        settings_controls::bounds(handle, "preview-name")?
            .size
            .height
            > baseline_name_height * 1.3,
        "preview title did not grow with the global font size"
    );
    polish::capture(handle, "preview-large-type-20-700", cx)?;
    full_preview(handle, entity, cx).await?;
    reveal(handle, entity, "preview-copy-path", cx).await?;
    click(handle, "preview-copy-path", cx)?;
    let copied_path = inspect(handle, entity, cx, |this, _, _| {
        this.native_clipboard.borrow().read_text()
    })??;
    ensure!(
        copied_path.as_deref() == Some(directory.join("portrait.bmp").to_string_lossy().as_ref()),
        "large typography made the full path copy control unusable"
    );
    polish::capture(handle, "preview-large-type-details-20-700", cx)?;
    completed.push("preview-global-font-size-and-weight-keep-scaled-text-and-path-copy-usable");
    click(handle, "close-preview", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| !this.show_preview)?,
        "preview close button failed"
    );
    completed.push("preview-close-remains-operable-after-scrolling-details");
    Ok(())
}
