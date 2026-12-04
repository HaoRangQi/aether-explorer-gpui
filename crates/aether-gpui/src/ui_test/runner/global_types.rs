use super::*;
use crate::state::{
    categories::{Family, Filter, Kind},
    projection::Row,
};

async fn choose(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    filter: Filter,
    count: usize,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.toggle_category_filter(Some(filter), window, cx);
            // 点击入口必须创建全盘范围；测试随后用独立目录替换扫描根，避免读取用户磁盘。
            assert_eq!(
                this.tab().pane().category_scope.as_ref().unwrap().root,
                Path::new("/")
            );
            this.tab_mut()
                .pane_mut()
                .category_scope
                .as_mut()
                .unwrap()
                .root = root.to_owned();
            this.load_active(cx);
        })
    })?;
    wait(
        handle,
        entity,
        cx,
        "global type scan and grouped projection",
        |this| {
            this.tab().pane().loading == LoadState::Ready
                && this.tab().pane().projected.indices.len() == count
        },
    )
    .await
}

pub(super) async fn run(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    root: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    wait(handle, entity, cx, "fixture", |this| {
        this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    let all = root.join("global-types");
    let current = all.join("first");
    let elsewhere = all.join("second/nested");
    std::fs::create_dir_all(&current)?;
    std::fs::create_dir_all(&elsewhere)?;
    for file in [
        current.join("same.jpg"),
        elsewhere.join("same.jpg"),
        elsewhere.join("film.mov"),
        current.join("notes.txt"),
    ] {
        std::fs::write(file, [])?;
    }
    go(handle, entity, &current, cx).await?;
    choose(handle, entity, &all, Filter::Family(Family::Media), 3, cx).await?;
    click(handle, ("sidebar-section", 1usize), cx)?;
    draw(handle, cx)?;
    ensure!(
        settings_controls::bounds(handle, "kind-images").is_ok(),
        "choosing Media did not expand its children"
    );
    ensure!(
        inspect(handle, entity, cx, |this, _, _| {
            let pane = this.tab().pane();
            pane.entries
                .iter()
                .any(|entry| entry.path == elsewhere.join("same.jpg"))
                && pane
                    .projected
                    .rows
                    .iter()
                    .filter(|row| matches!(row, Row::Header(_)))
                    .count()
                    == 2
        })?,
        "global result missed another directory or lost directory groups"
    );
    polish::capture(handle, "types-global-directories", cx)?;
    grouped_grid::run(handle, entity, completed, cx).await?;
    completed.push("type-entry-starts-at-root-expands-family-and-finds-matching-files-outside-current-directory");
    completed.push("matching-files-preserve-real-paths-and-are-grouped-by-full-parent-directory");
    entity.update(cx, |this, cx| {
        this.tab_mut().browser_mut().query = "same".into();
        this.reproject(cx);
    });
    wait(handle, entity, cx, "type name search", |this| {
        this.tab().pane().projected.indices.len() == 2
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .category_scope
            .as_ref()
            .unwrap()
            .stats
            .counts
            .count(Filter::Family(Family::Media)))?
            == 3,
        "name search changed scan counts"
    );
    entity.update(cx, |this, cx| {
        this.tab_mut().browser_mut().query.clear();
        this.reproject(cx);
    });
    choose(handle, entity, &all, Filter::Kind(Kind::Images), 2, cx).await?;
    completed.push("subtype-and-name-query-compose-without-changing-global-scan-counts");
    entity.update(cx, |this, cx| this.load_active(cx));
    wait(handle, entity, cx, "type refresh", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().projected.indices.len() == 2
    })
    .await?;
    click(handle, "clear-category-filter", cx)?;
    wait(handle, entity, cx, "return to original directory", |this| {
        this.tab().pane().loading == LoadState::Ready
            && this.tab().pane().location == aether_core::Location::Local(current.clone())
    })
    .await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .category_scope
            .is_none())?,
        "clearing left a global scope"
    );
    completed.push("refresh-keeps-root-scope-and-clear-restores-original-directory");
    choose(handle, entity, &all, Filter::Family(Family::Media), 3, cx).await?;
    handle.update(cx, |_, window, cx| {
        entity.update(cx, |this, cx| {
            this.load_active(cx);
            this.stop_category_scan(cx);
            this.navigate(aether_core::Location::Local(current.clone()), window, cx);
        })
    })?;
    wait(
        handle,
        entity,
        cx,
        "cancelled scan does not overwrite navigation",
        |this| {
            this.tab().pane().loading == LoadState::Ready
                && this.tab().pane().category_scope.is_none()
        },
    )
    .await?;
    polish::frames(handle, cx, 8).await?;
    ensure!(
        inspect(handle, entity, cx, |this, _, _| this
            .tab()
            .pane()
            .entries
            .iter()
            .all(|entry| entry.path.parent() == Some(current.as_path())))?,
        "late global scan overwrote a new directory"
    );
    completed.push("stop-and-navigation-cancel-old-scan-with-generation-protection");
    Ok(())
}
