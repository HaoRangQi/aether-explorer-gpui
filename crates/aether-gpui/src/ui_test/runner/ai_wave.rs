use super::*;
use gpui_kit_material::{color::ColorRole, theme::color};

fn sample(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<(f32, f32, usize)> {
    let bounds = theme_menus::bounds(handle, "ai-thinking")?;
    handle.update(cx, |_, window, cx| {
        window.draw(cx).clear(cx);
        let image = window.render_to_image()?;
        let viewport = window.viewport_size();
        let scale = image.width() as f32 / f32::from(viewport.width);
        let ink = color(ColorRole::PRIMARY);
        let expected = [ink.r, ink.g, ink.b].map(|value| (value * 255.).round() as u8);
        let left = (f32::from(bounds.left()) * scale).round() as u32;
        let right = (f32::from(bounds.right()) * scale).round() as u32;
        let top = (f32::from(bounds.top()) * scale).round() as u32;
        let bottom = (f32::from(bounds.bottom()) * scale).round() as u32;
        let mut active = Vec::new();
        for x in left..right {
            if (top..bottom).any(|y| {
                image.get_pixel(x, y).0[..3]
                    .iter()
                    .zip(expected)
                    .all(|(a, b)| a.abs_diff(b) <= 8)
            }) {
                active.push(x);
            }
        }
        let first = *active.first().context("no wave pixels")?;
        let last = *active.last().unwrap();
        let runs = 1 + active
            .windows(2)
            .filter(|pair| pair[1] > pair[0] + 2)
            .count();
        Ok((
            (first - left) as f32 / (right - left) as f32,
            (last - left) as f32 / (right - left) as f32,
            runs,
        ))
    })?
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let original = cx.update(|cx| cx.reduce_motion());
    cx.update(|cx| cx.set_reduce_motion(false));
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.show_dialog(Dialog::AI, window, cx);
            this.invalidate_ai();
            this.dialog_busy = true;
            cx.notify();
        })
    })?;
    polish::frames(handle, cx, 2).await?;
    let start = Instant::now();
    let mut samples = Vec::new();
    for (millis, name) in [
        (0, "start"),
        (4000, "middle"),
        (7400, "near-full"),
        (8400, "next-cycle"),
    ] {
        let duration = Duration::from_millis(millis);
        if let Some(remaining) = duration.checked_sub(start.elapsed()) {
            cx.background_executor().timer(remaining).await;
        }
        draw(handle, cx)?;
        let (left, right, runs) = sample(handle, cx)?;
        ensure!(
            left < 0.02 && runs == 1,
            "wave is not one segment anchored at zero: {left}, {right}, {runs}"
        );
        samples.push(right);
        polish::capture(handle, &format!("ai-wave-{name}"), cx)?;
    }
    ensure!(
        samples[0] < 0.2
            && (0.4..0.65).contains(&samples[1])
            && samples[2] > 0.85
            && samples[3] < 0.25,
        "wave did not grow over eight seconds and restart: {samples:?}"
    );
    completed.push("single-wave-grows-from-visible-zero-to-full-over-eight-seconds-and-loops");
    cx.update(|cx| cx.set_reduce_motion(true));
    polish::frames(handle, cx, 2).await?;
    let reduced = sample(handle, cx)?;
    cx.background_executor()
        .timer(Duration::from_millis(500))
        .await;
    draw(handle, cx)?;
    ensure!(reduced == sample(handle, cx)? && (0.48..0.52).contains(&reduced.1));
    polish::capture(handle, "ai-wave-reduced-motion", cx)?;
    completed.push("reduced-motion-keeps-one-static-half-width-wave");
    if let Some(directory) = std::env::var_os("AETHER_UI_POLISH_CAPTURE_DIR") {
        std::fs::write(
            PathBuf::from(directory).join("wave-samples.json"),
            serde_json::to_vec_pretty(
                &json!({"seconds":[0,4,7.4,8.4],"rightFractions":samples,"reduced":reduced}),
            )?,
        )?;
    }
    click(handle, "dialog-cancel", cx)?;
    cx.update(|cx| cx.set_reduce_motion(original));
    Ok(())
}
