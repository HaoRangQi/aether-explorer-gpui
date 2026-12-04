use super::*;

fn bounds(handle: AnyWindowHandle, id: &'static str) -> Result<Bounds<Pixels>> {
    super::super::BOUNDS
        .with(|all| all.borrow().get(&(handle.window_id(), id.into())).copied())
        .with_context(|| format!("missing {id} bounds"))
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "notice fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let original_reduce = cx.update(|cx| cx.reduce_motion());
    cx.update(|cx| cx.set_reduce_motion(false));
    draw(handle, cx)?;
    let before = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    let focused = inspect(handle, entity, cx, |_, window, cx| window.focused(cx))?;
    let started = Instant::now();
    entity.update(cx, |this, cx| {
        this.show_notice("扩展动作已完成".into(), cx);
    });
    polish::frames(handle, cx, 2).await?;
    let initial = rendered_progress(handle, cx)?;
    polish::capture(handle, "notice-initial", cx)?;
    let toast = bounds(handle, "notice-toast")?;
    ensure!(
        toast.size.width <= px(420.),
        "notice still fills a layout row: {toast:?}"
    );
    ensure!(
        toast.size.height <= px(80.),
        "notice is oversized: {toast:?}"
    );
    let after = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    ensure!(
        before == after,
        "notice reflowed the file viewport: {before:?} -> {after:?}"
    );
    ensure!(
        focused == inspect(handle, entity, cx, |_, window, cx| window.focused(cx))?,
        "notice stole keyboard focus"
    );
    let ring = bounds(handle, "notice-progress")?;
    let close = bounds(handle, "dismiss-notice")?;
    ensure!(
        ring.size == size(px(48.), px(48.)),
        "Wave4dp ring box changed: {ring:?}"
    );
    ensure!(
        (ring.center().x - close.center().x).abs() < px(1.)
            && (ring.center().y - close.center().y).abs() < px(1.),
        "X is not centered inside countdown ring"
    );
    ensure!(
        ring.left() <= close.left()
            && ring.top() <= close.top()
            && ring.right() >= close.right()
            && ring.bottom() >= close.bottom(),
        "close button obscures the countdown ring"
    );
    completed.push("compact-toast-does-not-reflow-files");

    pause(
        handle,
        cx,
        Duration::from_millis(1500).saturating_sub(started.elapsed()),
    )
    .await?;
    let middle = rendered_progress(handle, cx)?;
    ensure!(
        initial > 80. && middle > 10. && middle < initial - 25.,
        "countdown did not decrease: {initial} -> {middle}"
    );
    polish::capture(handle, "notice-countdown-middle", cx)?;
    let started = Instant::now();
    publish(entity, "三秒计时验收", cx);
    wait(handle, entity, cx, "three-second notice expiry", |this| {
        this.notice.current.is_none()
    })
    .await?;
    ensure!(
        started.elapsed() >= Duration::from_millis(2900)
            && started.elapsed() < Duration::from_millis(3800),
        "notice did not expire at three seconds: {:?}",
        started.elapsed()
    );
    completed.push("countdown-decreases-and-dismisses-at-three-seconds");

    publish(entity, "相同提示重新计时", cx);
    let first_deadline = inspect(handle, entity, cx, |this, _, _| {
        this.notice.current.as_ref().unwrap().deadline
    })?;
    pause(handle, cx, Duration::from_millis(1600)).await?;
    publish(entity, "相同提示重新计时", cx);
    ensure!(
        fraction(handle, entity, cx)? > 0.95,
        "replacement did not reset the countdown"
    );
    pause(handle, cx, Duration::from_millis(1550)).await?;
    ensure!(
        Instant::now() > first_deadline
            && inspect(handle, entity, cx, |this, _, _| this
                .notice
                .current
                .is_some())?,
        "old timeout dismissed a replacement with identical text"
    );
    wait(handle, entity, cx, "replacement expiry", |this| {
        this.notice.current.is_none()
    })
    .await?;
    completed.push("identical-message-restarts-without-stale-timeout");

    publish(entity, "悬停暂停，移开继续", cx);
    pause(handle, cx, Duration::from_millis(700)).await?;
    polish::move_pointer(handle, bounds(handle, "dismiss-notice")?.center(), cx)?;
    polish::frames(handle, cx, 3).await?;
    let paused = rendered_progress(handle, cx)?;
    pause(handle, cx, Duration::from_millis(3300)).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .notice
            .current
            .is_some())?,
        "hovering X did not pause dismissal"
    );
    ensure!(
        (rendered_progress(handle, cx)? - paused).abs() < 2.,
        "hovering X did not freeze the ring"
    );
    polish::capture(handle, "notice-hover-paused", cx)?;
    let resumed = Instant::now();
    polish::move_pointer(handle, point(px(900.), px(20.)), cx)?;
    wait(handle, entity, cx, "resumed notice expiry", |this| {
        this.notice.current.is_none()
    })
    .await?;
    ensure!(
        resumed.elapsed() > Duration::from_millis(1800)
            && resumed.elapsed() < Duration::from_millis(2700),
        "resume did not use remaining time: {:?}",
        resumed.elapsed()
    );
    completed.push("close-hover-pauses-countdown-and-resumes-remaining-time");

    publish(entity, "手动关闭", cx);
    polish::frames(handle, cx, 2).await?;
    click(handle, "dismiss-notice", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .notice
            .current
            .is_none())?,
        "X did not close immediately"
    );
    publish(entity, "关闭后再次提示", cx);
    ensure!(
        fraction(handle, entity, cx)? > 0.95,
        "notice did not restart after manual close"
    );
    polish::frames(handle, cx, 3).await?;
    let paused = rendered_progress(handle, cx)?;
    pause(handle, cx, Duration::from_millis(3100)).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .notice
            .current
            .is_some())?
            && (rendered_progress(handle, cx)? - paused).abs() < 2.,
        "a replacement under the stationary pointer did not stay paused"
    );
    polish::move_pointer(handle, point(px(900.), px(20.)), cx)?;
    completed.push("close-button-dismisses-immediately-and-next-notice-works");

    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(600.))))?;
    entity.update(cx, |this, cx| {
        this.error = Some("错误提示保持显示，需手动关闭".into());
        this.show_notice("文件操作完成，详细结果可在操作历史查看。".repeat(12), cx);
    });
    polish::frames(handle, cx, 3).await?;
    let narrow = bounds(handle, "notice-toast")?;
    let viewport = inspect(handle, entity, cx, |this, _, _| {
        *this.pointer.viewport.borrow()
    })?;
    ensure!(
        narrow.size.width <= px(420.)
            && narrow.size.height <= px(80.)
            && narrow.left() >= viewport.left()
            && narrow.right() <= viewport.right()
            && narrow.bottom() <= viewport.bottom(),
        "long narrow toast escaped the file viewport: {narrow:?} / {viewport:?}"
    );
    polish::capture(handle, "notice-narrow-long-message", cx)?;
    click(handle, "dismiss-notice", cx)?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this.error.is_some())?,
        "dismissing notice removed persistent error"
    );
    completed.push("narrow-long-message-stays-compact-above-error-and-status");

    cx.update(|cx| cx.set_reduce_motion(true));
    polish::move_pointer(handle, point(px(700.), px(20.)), cx)?;
    publish(entity, "减少动态效果时仍保留三秒", cx);
    pause(handle, cx, Duration::from_millis(350)).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .notice
            .current
            .is_some())?,
        "Reduce Motion dismissed the notice immediately"
    );
    polish::capture(handle, "notice-reduced-motion", cx)?;
    // No drawing or animation frames while waiting: timeout must own dismissal.
    cx.background_executor()
        .timer(Duration::from_millis(2800))
        .await;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .notice
            .current
            .is_none()
            && this.error.is_some())?,
        "unrendered reduced-motion expiry failed or cleared the error"
    );
    completed.push("reduced-motion-and-no-frames-still-expire-with-error-preserved");
    cx.update(|cx| cx.set_reduce_motion(original_reduce));
    entity.update(cx, |this, cx| {
        this.error = None;
        cx.notify();
    });
    handle.update(cx, |_, window, _| window.resize(size(px(1200.), px(800.))))?;
    draw(handle, cx)?;
    Ok(())
}

fn publish(entity: &Entity<Explorer>, message: &str, cx: &mut AsyncApp) {
    entity.update(cx, |this, cx| this.show_notice(message.to_owned(), cx));
}

fn fraction(handle: AnyWindowHandle, entity: &Entity<Explorer>, cx: &mut AsyncApp) -> Result<f32> {
    inspect(handle, entity, cx, |this, _, _| {
        this.notice
            .current
            .as_ref()
            .map(|notice| crate::views::chrome::notice::remaining(notice.deadline, Instant::now()))
    })?
    .context("notice is absent during countdown")
}

fn rendered_progress(handle: AnyWindowHandle, cx: &mut AsyncApp) -> Result<f64> {
    let tree = handle
        .update(cx, |_, window, _| window.debug_a11y_tree_json())?
        .context("missing accessibility tree")?;
    fn find(value: &serde_json::Value) -> Option<f64> {
        if value
            .get("element_id")
            .and_then(|id| id.as_str())
            .is_some_and(|id| id.contains("notice-ring"))
        {
            return value.get("aria")?.get("numeric_value")?.as_f64();
        }
        match value {
            serde_json::Value::Array(items) => items.iter().find_map(find),
            serde_json::Value::Object(items) => items.values().find_map(find),
            _ => None,
        }
    }
    find(&serde_json::from_str(&tree)?).context("countdown progress is missing from rendered tree")
}

async fn pause(handle: AnyWindowHandle, cx: &mut AsyncApp, duration: Duration) -> Result<()> {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        polish::frames(handle, cx, 1).await?;
    }
    polish::frames(handle, cx, 2).await
}
