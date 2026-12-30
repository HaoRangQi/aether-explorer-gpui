//! 仅供显式选择的 macOS 实机冒烟场景。只挂载自己生成的映像，不接受外部设备路径。
use super::*;
use std::{fs, process::Command};

struct TestImage {
    file: PathBuf,
    mount: PathBuf,
    marker: String,
}

impl TestImage {
    fn create(root: &Path, name: &str, label: &str) -> Result<Self> {
        let seed = root.with_extension(label);
        fs::create_dir(&seed)?;
        let marker = uuid::Uuid::new_v4().to_string();
        fs::write(seed.join(".aether-fixture"), &marker)?;
        fs::write(seed.join(format!("{label}.txt")), label)?;
        let file = root.with_extension(format!("{label}.dmg"));
        ensure!(
            Command::new("/usr/bin/hdiutil")
                .args([
                    "create",
                    "-quiet",
                    "-size",
                    "64m",
                    "-fs",
                    "APFS",
                    "-format",
                    "UDRW",
                    "-volname",
                    name,
                    "-srcfolder"
                ])
                .arg(&seed)
                .arg(&file)
                .status()?
                .success(),
            "image creation failed"
        );
        fs::remove_file(seed.join(".aether-fixture"))?;
        fs::remove_file(seed.join(format!("{label}.txt")))?;
        fs::remove_dir(seed)?;
        Ok(Self {
            file,
            mount: Path::new("/Volumes").join(name),
            marker,
        })
    }

    fn mounted(&self) -> bool {
        fs::read_to_string(self.mount.join(".aether-fixture")).is_ok_and(|id| id == self.marker)
    }

    fn attach(&self) -> Result<()> {
        ensure!(!self.mount.try_exists()?, "fixture mount point occupied");
        ensure!(
            Command::new("/usr/bin/hdiutil")
                .args(["attach", "-quiet", "-nobrowse", "-noautoopen"])
                .arg(&self.file)
                .status()?
                .success()
                && self.mounted(),
            "test image did not mount"
        );
        Ok(())
    }

    fn detach(&self) -> Result<()> {
        ensure!(self.mounted(), "not our test image");
        ensure!(
            Command::new("/usr/sbin/diskutil")
                .arg("eject")
                .arg(&self.mount)
                .status()?
                .success()
                && !self.mount.try_exists()?,
            "test image did not detach"
        );
        Ok(())
    }
}

impl Drop for TestImage {
    fn drop(&mut self) {
        if self.mounted()
            && let Err(error) = self.detach()
        {
            eprintln!("test image cleanup: {error:#}");
            return;
        }
        if matches!(self.mount.try_exists(), Ok(false))
            && let Err(error) = fs::remove_file(&self.file)
        {
            eprintln!("test fixture cleanup: {error}");
        }
    }
}

async fn storage_row(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    image: &TestImage,
    cx: &mut AsyncApp,
) -> Result<usize> {
    let generation = entity.read_with(cx, |this, _| this.storage_generation);
    let action = if entity.read_with(cx, |this, _| this.page == Page::Storage) {
        "refresh-volumes"
    } else {
        "storage"
    };
    click(handle, action, cx)?;
    wait(handle, entity, cx, "live storage list", |this| {
        this.page == Page::Storage && this.storage_generation > generation && !this.storage_loading
    })
    .await?;
    image_row(handle, entity, image, cx)
}

fn image_row(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    image: &TestImage,
    cx: &mut AsyncApp,
) -> Result<usize> {
    let (index, row) = entity
        .read_with(cx, |this, _| {
            this.volumes
                .iter()
                .enumerate()
                .find(|(_, volume)| volume.path == image.mount)
                .map(|(i, v)| (i, v.clone()))
        })
        .context("test image missing from storage")?;
    ensure!(image.mounted() && !row.is_external && !row.is_root && row.filesystem == "apfs");
    ensure!(
        row.can_eject,
        "macOS ejectable image has no ordinary eject action"
    );
    let action = if entity.read_with(cx, |this, _| this.page == Page::Home) {
        "home-drive-eject"
    } else {
        ensure!(visible_volumes(handle, cx)?.contains(&row.name));
        "eject"
    };
    let label = format!("{} {}", crate::i18n::tr("弹出磁盘"), row.name);
    ensure!(
        handle.update(cx, |_, window, _| window
            .find_all_by_role(Role::Button)
            .iter()
            .any(|b| b.path().contains(&ElementId::from((action, index)))
                && b.label() == Some(label.as_str())))?,
        "{action} must announce the selected disk: {label}"
    );
    Ok(index)
}

fn check_pending(entity: &Entity<Explorer>, image: &TestImage, cx: &AsyncApp) -> Result<()> {
    ensure!(
        image.mounted()
            && entity.read_with(cx, |this, _| {
                this.dialog == Some(Dialog::EjectVolume)
                    && !this.force_volume_eject
                    && this
                        .pending_volume_eject
                        .as_ref()
                        .is_some_and(|v| v.path == image.mount && !v.is_external)
            }),
        "unexpected eject confirmation"
    );
    Ok(())
}

async fn open_preview(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    image: &TestImage,
    index: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    click(handle, ("open-volume", index), cx)?;
    wait(handle, entity, cx, "open mounted folder", |this| {
        let pane = this.tab().pane();
        this.local_directory().as_ref() == Some(&image.mount)
            && pane.loading == LoadState::Ready
            && pane.entries.iter().any(|e| e.display_name == "原盘.txt")
    })
    .await?;
    check_files(handle, entity, &["原盘.txt"], cx)?;
    if !entity.read_with(cx, |this, _| this.show_preview) {
        key(handle, "cmd-i", cx)?;
    }
    wait(handle, entity, cx, "preview from test disk", |this| {
        this.preview_text.as_deref() == Some("原盘")
    })
    .await
}

fn disconnected(this: &Explorer) -> bool {
    let pane = this.tab().pane();
    matches!(pane.loading, LoadState::Failed(_))
        && !pane.watching
        && pane.entries.is_empty()
        && pane.selection.targets().is_empty()
        && pane.projected.indices.is_empty()
        && this.preview_text.is_none()
        && this.preview_attachment.is_none()
}

pub(crate) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let name = format!(
        "Aether-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..12]
    );
    let first = TestImage::create(root, &name, "原盘")?;
    let second = TestImage::create(root, &name, "重接")?;
    first.attach()?;
    go(handle, entity, root, cx).await?;
    click(handle, "sidebar-home", cx)?;
    wait(handle, entity, cx, "home drives", |this| {
        this.page == Page::Home && !this.home.loading && !this.storage_loading
    })
    .await?;
    let index = image_row(handle, entity, &first, cx)?;
    click(handle, ("home-drive-eject", index), cx)?;
    check_pending(entity, &first, cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(
        first.mounted()
            && entity.read_with(cx, |this, _| {
                this.page == Page::Home
                    && this.dialog.is_none()
                    && this.pending_volume_eject.is_none()
            })
    );
    completed.push("home-labelled-eject-opens-the-same-disk-and-cancels-in-place");

    zoom::scroll(
        handle,
        point(px(120.), px(450.)),
        ScrollDelta::Pixels(point(px(0.), px(-600.))),
        false,
        cx,
    )?;
    polish::frames(handle, cx, 10).await?;
    click(handle, "volumes", cx)?;
    wait(handle, entity, cx, "external devices", |this| {
        this.page == Page::ExternalVolumes && !this.storage_loading
    })
    .await?;
    ensure!(!visible_volumes(handle, cx)?.contains(&name));
    let index = storage_row(handle, entity, &first, cx).await?;
    polish::capture(handle, "storage-image", cx)?;
    click(handle, ("eject", index), cx)?;
    check_pending(entity, &first, cx)?;
    click(handle, "dialog-cancel", cx)?;
    ensure!(first.mounted() && entity.read_with(cx, |this, _| this.pending_volume_eject.is_none()));
    completed.push("apfs-image-in-storage-only-with-labelled-eject-and-safe-cancel");

    open_preview(handle, entity, &first, index, cx).await?;
    first.detach()?;
    key(handle, "cmd-r", cx)?;
    wait(handle, entity, cx, "detached volume", disconnected).await?;
    polish::capture(handle, "storage-image-detached", cx)?;
    second.attach()?;
    click(handle, ("retry-directory", 0usize), cx)?;
    wait(handle, entity, cx, "load replacement volume", |this| {
        let pane = this.tab().pane();
        pane.loading == LoadState::Ready
            && pane.watching
            && pane.entries.iter().any(|e| e.display_name == "重接.txt")
            && !pane.entries.iter().any(|e| e.display_name == "原盘.txt")
    })
    .await?;
    fs::write(second.mount.join("新文件.txt"), "live")?;
    wait(
        handle,
        entity,
        cx,
        "replacement volume subscription",
        |this| {
            this.tab()
                .pane()
                .entries
                .iter()
                .any(|e| e.display_name == "新文件.txt")
        },
    )
    .await?;
    completed.push("system-detach-retry-same-mount-and-observe-new-files");

    let index = storage_row(handle, entity, &second, cx).await?;
    click(handle, ("eject", index), cx)?;
    check_pending(entity, &second, cx)?;
    second.detach()?;
    first.attach()?;
    click(handle, "dialog-confirm", cx)?;
    wait(handle, entity, cx, "refuse stale confirmation", |this| {
        !this.dialog_busy && this.dialog_error.is_some()
    })
    .await?;
    ensure!(first.mounted(), "stale confirmation ejected replacement");
    polish::capture(handle, "storage-image-replaced", cx)?;
    click(handle, "dialog-cancel", cx)?;
    completed.push("stale-eject-confirmation-refuses-same-name-replacement");

    let index = storage_row(handle, entity, &first, cx).await?;
    open_preview(handle, entity, &first, index, cx).await?;
    let index = storage_row(handle, entity, &first, cx).await?;
    click(handle, ("eject", index), cx)?;
    check_pending(entity, &first, cx)?;
    click(handle, "dialog-confirm", cx)?;
    wait(
        handle,
        entity,
        cx,
        "eject fixture through application",
        |this| {
            this.dialog.is_none()
                && !this.storage_loading
                && !this.volumes.iter().any(|v| v.path == first.mount)
        },
    )
    .await?;
    ensure!(!first.mount.try_exists()? && !visible_volumes(handle, cx)?.contains(&name));
    completed.push("confirmed-app-eject-removes-mounted-volume-and-refreshes-storage");
    wait(handle, entity, cx, "ejected pane and preview", disconnected).await?;
    completed
        .push("app-eject-invalidates-the-open-directory-and-selection-preview-without-refresh");
    Ok(())
}
