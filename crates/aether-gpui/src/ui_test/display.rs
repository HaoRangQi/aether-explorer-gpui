//! 仅在测试构建按要求使用内屏。外屏可能是主屏，禁止回退。
use anyhow::ensure;
use gpui_kit::*;

fn target(value: Option<&str>, builtin: Option<DisplayId>) -> anyhow::Result<Option<DisplayId>> {
    match value {
        None => Ok(None),
        Some("builtin") => builtin
            .map(Some)
            .ok_or_else(|| anyhow::anyhow!("No active, unmirrored built-in display")),
        _ => anyhow::bail!("AETHER_UI_DISPLAY must be builtin"),
    }
}

fn builtin(id: DisplayId) -> bool {
    u32::try_from(u64::from(id))
        .is_ok_and(aether_platform::workspace::testing::is_independent_builtin_display)
}

pub(crate) fn open_window<V: Render>(
    mut options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> anyhow::Result<(AnyWindowHandle, Entity<V>)> {
    if !super::pinned_display() {
        return gpui_kit::open_window(options, cx, build);
    }
    let requested = std::env::var("AETHER_UI_DISPLAY")?;
    let available = cx
        .displays()
        .into_iter()
        .map(|d| d.id())
        .find(|id| builtin(*id));
    let id = target(Some(&requested), available)?
        .ok_or_else(|| anyhow::anyhow!("No display selected"))?;
    let Some(WindowBounds::Windowed(bounds)) = options.window_bounds else {
        anyhow::bail!("Pinned tests require windowed bounds");
    };
    let area = cx
        .find_display(id)
        .ok_or_else(|| anyhow::anyhow!("Built-in display disconnected"))?
        .visible_bounds();
    ensure!(
        area.size.width >= bounds.size.width && area.size.height >= bounds.size.height,
        "Window does not fit built-in display"
    );
    options.display_id = Some(id);
    options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered_at(
        area.center(),
        bounds.size,
    )));
    // AppKit 在首次 orderFront 后才修正坐标，先隐藏创建并核对真实 NSWindow 所在屏幕。
    let show = options.show;
    options.focus = false;
    options.show = false;
    let (handle, entity) = gpui_kit::open_window(options, cx, build)?;
    handle.update(cx, |_, window, cx| {
        if !builtin(id) || window.display(cx).is_none_or(|display| display.id() != id) {
            window.remove_window();
            anyhow::bail!("Window is not on the requested built-in display");
        }
        eprintln!("AETHER_UI_DISPLAY builtin {} show={show}", u64::from(id));
        if show {
            window.activate_window();
        }
        Ok(())
    })??;
    Ok((handle, entity))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn display_selection_never_substitutes_the_primary_display() {
        let id = DisplayId::new(7);
        assert_eq!(target(None, Some(id)).unwrap(), None);
        assert_eq!(target(Some("builtin"), Some(id)).unwrap(), Some(id));
        assert!(target(Some("builtin"), None).is_err());
        assert!(target(Some("external"), Some(id)).is_err());
    }
}
