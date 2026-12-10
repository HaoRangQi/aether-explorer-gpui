use super::*;

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "permission onboarding", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    wait(
        handle,
        entity,
        cx,
        "first-launch permission notice",
        |this| this.notice.current.is_some() && this.settings.bool("permissionOnboardingShown"),
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .notice
            .current
            .as_ref()
            .is_some_and(|notice| matches!(
                notice.action,
                Some(crate::views::chrome::notice::NoticeAction::PermissionSettings)
            )))?,
        "first-launch notice did not offer permission settings"
    );
    completed.push("first-launch-permission-notice-is-persisted-once");

    click(handle, "notice-action", cx)?;
    wait(
        handle,
        entity,
        cx,
        "permission settings destination",
        |this| {
            this.page == Page::Settings
                && this.settings_section == 5
                && this.notice.current.is_none()
        },
    )
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.services
                .store
                .load_settings()
                .is_ok_and(|settings| settings.bool("permissionOnboardingShown"))
        })?,
        "permission onboarding flag was not persisted"
    );
    completed.push("permission-notice-action-opens-permissions-and-persists");
    Ok(())
}

pub(super) async fn reload(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "permission onboarding reload", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            this.settings.bool("permissionOnboardingShown") && this.notice.current.is_none()
        })?,
        "permission onboarding notice repeated after the first launch"
    );
    completed.push("permission-onboarding-does-not-repeat-after-restart");
    Ok(())
}
