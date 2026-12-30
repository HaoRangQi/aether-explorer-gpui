//! 使用编译后才分配 ID 的真实导航集合包。
use super::*;
use aether_core::Location;
use aether_core::plugins::{
    PluginPackage, PluginRegistry,
    sidebar::{CustomItem, DirectoryTarget, Section},
};

pub(super) async fn exercise(
    handle: AnyWindowHandle,
    entity: &Entity<Explorer>,
    external: &Path,
    completed: &mut Vec<&str>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let root = entity
        .read_with(cx, |this, _| this.local_directory())
        .context("Collections require a local fixture")?;
    let original_sidebar =
        entity.read_with(cx, |this, _| PluginRegistry::from_settings(&this.settings));
    let original_size = handle.update(cx, |_, window, _| window.viewport_size())?;
    let snapshot = |this: &Explorer| {
        (
            this.tab().id,
            this.local_directory(),
            this.tab().pane().selection.selected.clone(),
        )
    };
    let initial = entity.read_with(cx, |this, _| snapshot(this));
    let bytes = std::fs::read(external.join("collections.json"))?;
    let package = aether_core::skin_plugins::SkinPackage::parse(&bytes)?;
    let draft = scene_drafts(entity, cx).join("collections-draft.json");
    std::fs::write(&draft, &bytes)?;
    entity.update(cx, |this, cx| this.start_skin_trial(draft.clone(), cx));
    wait(handle, entity, cx, "navigation collection trial", |this| {
        this.appearance.skin.as_ref() == &package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 16).await?;
    let bounds = |id: &str| settings_controls::bounds(handle, id.to_owned());
    ensure!(bounds("collection-favorites")?.right() <= bounds("tree-files")?.left());
    ensure!(entity.read_with(cx, |this, _| snapshot(this) == initial));
    ensure!(
        bounds("template-navigation-home-directory-title")?.right()
            <= bounds("template-navigation-home-directory-icon")?.left()
    );
    ensure!(bounds("collection-devices")?.bottom() <= bounds("tree-files")?.top());
    ensure!(bounds("collection-tags")?.top() >= bounds("tree-files")?.bottom());
    capture(handle, "collections-wide", cx).await?;
    let mut sidebar = PluginPackage::parse(include_bytes!(
        "../../../../../../plugins/sidebar-customizer/aether-plugin.json"
    ))?;
    sidebar.id = "test.collection-navigation".into();
    sidebar.contributes.sidebar.hidden_items = vec!["desktop".into()];
    sidebar.contributes.sidebar.item_order.insert(
        Section::Favorites,
        vec!["downloads".into(), "sidebar-home".into()],
    );
    sidebar.contributes.sidebar.items.push(CustomItem {
        id: "collection-target".into(),
        label: "试用目标".into(),
        section: Section::Favorites,
        target: DirectoryTarget::Directory {
            path: root.join("destination").to_string_lossy().into_owned(),
        },
    });
    let mut registry = original_sidebar.clone();
    registry.install(sidebar)?;
    registry.activate(Some("test.collection-navigation"))?;
    entity.update(cx, |this, cx| {
        this.set_setting("plugins", json!(registry), cx)
    });
    polish::frames(handle, cx, 12).await?;
    ensure!(
        bounds("template-navigation-downloads-title")?.top()
            < bounds("template-navigation-sidebar-home-title")?.top()
    );
    ensure!(!plugin_rows::present(
        handle,
        "template-navigation-desktop-title",
        cx
    )?);
    click(handle, "sidebar-custom:collection-target".to_owned(), cx)?;
    wait(handle, entity, cx, "collection navigation", |this| {
        this.local_directory() == Some(root.join("destination"))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    click(handle, "tree-Back", cx)?;
    wait(handle, entity, cx, "collection history", |this| {
        this.local_directory().as_ref() == Some(&root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    completed.push("navigation-collections-layout-and-events");

    let mut changed: serde_json::Value = serde_json::from_slice(&bytes)?;
    let children = changed["contributes"]["skin"]["ui"]["wide"]["body"]["children"]
        .as_array_mut()
        .unwrap();
    children[0]["template"]["children"]
        .as_array_mut()
        .unwrap()
        .swap(0, 1);
    let mut tags = children[1]["children"].as_array_mut().unwrap().remove(3);
    tags["axis"] = json!("column");
    children.swap(0, 1);
    children.push(tags);
    let revised = serde_json::to_vec(&changed)?;
    let revised_package = aether_core::skin_plugins::SkinPackage::parse(&revised)?;
    std::fs::write(&draft, &revised)?;
    wait(handle, entity, cx, "live collection reorder", |this| {
        this.appearance.skin.as_ref() == &revised_package.contributes.skin
    })
    .await?;
    polish::frames(handle, cx, 14).await?;
    ensure!(bounds("collection-favorites")?.left() >= bounds("tree-files")?.right());
    ensure!(
        bounds("template-navigation-home-directory-icon")?.right()
            <= bounds("template-navigation-home-directory-title")?.left()
    );
    capture(handle, "collections-revised", cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "dark".into(), cx));
    settled(handle, entity, cx).await?;
    capture(handle, "collections-dark", cx).await?;
    entity.update(cx, |this, cx| this.set_setting("mode", "light".into(), cx));
    handle.update(cx, |_, window, _| window.resize(size(px(900.), px(720.))))?;
    polish::frames(handle, cx, 14).await?;
    ensure!(
        bounds("tree-files")?.size.width >= px(340.)
            && bounds("collection-tags")?.right() <= px(900.)
    );
    capture(handle, "collections-compact", cx).await?;
    handle.update(cx, |_, window, _| window.resize(original_size))?;
    polish::frames(handle, cx, 12).await?;
    let tagged = Location::Local(root.join("alpha.txt"));
    let store = entity.read_with(cx, |this, _| this.services.store.clone());
    let old_tags = store.tags_for(&tagged)?;
    let mut values = old_tags.clone();
    values.push("collection-project".into());
    store.assign_tags(&tagged, &values)?;
    click(handle, "tag-all", cx)?;
    wait(handle, entity, cx, "collection custom tags", |this| {
        !this.sidebar.projection_pending_for_test()
    })
    .await?;
    polish::frames(handle, cx, 10).await?;
    click(handle, "custom-tag:collection-project".to_owned(), cx)?;
    wait(handle, entity, cx, "collection tag target", |this| {
        this.tab().pane().location
            == Location::Collection(aether_core::CollectionId::Tag(aether_core::TagId(
                "collection-project".into(),
            )))
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    ensure!(entity.read_with(cx, |this, _| {
        this.tab()
            .pane()
            .entries
            .iter()
            .any(|item| item.key.0 == tagged)
    }));
    click(handle, "tree-Back", cx)?;
    wait(handle, entity, cx, "return from collection tag", |this| {
        this.local_directory().as_ref() == Some(&root)
            && this.tab().pane().loading == LoadState::Ready
    })
    .await?;
    store.assign_tags(&tagged, &old_tags)?;
    click(handle, "tag-all", cx)?;
    let mut hidden = registry
        .layout("test.collection-navigation")
        .unwrap()
        .clone();
    hidden.hidden_sections.push(Section::Favorites);
    registry.configure("test.collection-navigation", hidden)?;
    entity.update(cx, |this, cx| {
        this.set_setting("plugins", json!(registry), cx)
    });
    polish::frames(handle, cx, 10).await?;
    ensure!(bounds("collection-empty-favorites")?.size.width > px(0.));
    capture(handle, "collections-empty", cx).await?;
    entity.update(cx, |this, cx| {
        this.set_setting("plugins", json!(original_sidebar), cx)
    });
    changed["contributes"]["skin"]["ui"]["wide"]["body"]["children"][1]["source"] =
        json!("runScript");
    std::fs::write(&draft, serde_json::to_vec(&changed)?)?;
    wait(
        handle,
        entity,
        cx,
        "reject invalid collection source",
        |this| {
            this.skin_trial
                .as_ref()
                .is_some_and(|trial| trial.error.is_some())
        },
    )
    .await?;
    ensure!(entity.read_with(cx, |this, _| this.appearance.skin.as_ref()
        == &revised_package.contributes.skin));
    click(handle, "skin-trial-cancel", cx)?;
    polish::frames(handle, cx, 12).await?;
    std::fs::write(&draft, &revised)?;
    entity.update(cx, |this, cx| this.start_skin_trial(draft.clone(), cx));
    wait(handle, entity, cx, "collection recovery", |this| {
        this.appearance.skin.as_ref() == &revised_package.contributes.skin
    })
    .await?;
    click(handle, "skin-trial-apply", cx)?;
    settled(handle, entity, cx).await?;
    ensure!(current(handle, entity, cx)? == revised_package.id);
    apply(handle, entity, "aether.default", cx).await?;
    let selected = entity.read_with(cx, |this, _| {
        this.tab().pane().selection.selected == initial.2
    });
    if !selected {
        let id = list_columns::check_id(handle, entity, 0, Some("alpha.txt"), cx)?;
        click(handle, id, cx)?;
    }
    ensure!(entity.read_with(cx, |this, _| snapshot(this) == initial));
    completed.push("navigation-collections-live-edit-tags-and-recovery");
    Ok(())
}
