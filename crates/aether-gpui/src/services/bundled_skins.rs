//! 只读取应用包内的皮肤。在首个窗口打开前合并一次，不从源码目录预装。
use aether_core::{
    AppErrorKind, Settings, Store,
    skin_plugins::{BUNDLED_SKINS, MAX_BYTES, SkinPackage, SkinRegistry},
};
use std::{fs::File, io::Read, path::Path};

fn directory(executable: &Path) -> Option<std::path::PathBuf> {
    let parent = executable.parent()?;
    Some(if cfg!(target_os = "macos") {
        parent.join("../Resources/Plugins/Skins")
    } else {
        parent.join("plugins/Skins")
    })
}

pub(super) fn load(
    store: &Store,
    executable: &Path,
) -> aether_core::Result<(Settings, Vec<SkinPackage>)> {
    let mut catalog = Vec::new();
    let mut settings = store.load_settings()?;
    let Some(root) = directory(executable).filter(|path| path.is_dir()) else {
        return Ok((settings, catalog));
    };
    let mut registry = SkinRegistry::from_settings(&settings);
    let mut changed = false;
    for (id, name) in BUNDLED_SKINS {
        let path = root.join(name);
        if !path.is_file() {
            continue;
        }
        let mut bytes = Vec::new();
        let result = File::open(path)
            .and_then(|file| file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes));
        if result.is_err() {
            eprintln!("Could not read bundled skin: {name}");
            continue;
        }
        if let Ok(package) = SkinPackage::parse(&bytes)
            && package.id == id
        {
            catalog.push(package);
        }
        match registry.sync_bundled(id, &bytes) {
            Ok(updated) => changed |= updated,
            Err(error) => eprintln!("Skipping invalid bundled skin {name}: {error}"),
        }
    }
    if !changed {
        return Ok((settings, catalog));
    }
    settings.set("skinPlugins", serde_json::to_value(registry)?)?;
    let saved = match store.save_settings(&settings, settings.revision) {
        // 另一进程已先保存。优先使用它的选择，不用旧快照覆盖。
        Err(error) if error.kind == AppErrorKind::Conflict => store.load_settings(),
        result => result,
    }?;
    Ok((saved, catalog))
}

#[cfg(test)]
fn startup_settings(store: &Store, executable: &Path) -> aether_core::Result<Settings> {
    Ok(load(store, executable)?.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::skin_plugins::{SkinPackage, default_package};
    use std::fs;

    fn setup(root: &Path) -> anyhow::Result<(Store, std::path::PathBuf, std::path::PathBuf)> {
        let store = Store::open(&root.join("settings.db"))?;
        let executable = root.join("MacOS").join("Aether");
        fs::create_dir_all(executable.parent().unwrap())?;
        let skins = directory(&executable).unwrap();
        fs::create_dir_all(&skins)?;
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/skins");
        for (_, file) in BUNDLED_SKINS {
            fs::copy(source.join(file), skins.join(file))?;
        }
        Ok((store, executable, skins))
    }

    #[test]
    fn first_start_keeps_default_then_respects_disabled_and_removed_skins() -> anyhow::Result<()> {
        let temp = tempfile::tempdir()?;
        let (store, exe, _) = setup(temp.path())?;
        let (mut settings, catalog) = load(&store, &exe)?;
        assert_eq!(catalog.len(), 4);
        let mut registry = SkinRegistry::from_settings(&settings);
        assert_eq!(registry.current(), default_package());
        assert_eq!(registry.packages.len(), 4);
        for (id, _) in BUNDLED_SKINS {
            registry.select(id)?;
        }
        assert_eq!(settings.revision, 1);
        assert_eq!(startup_settings(&store, &exe)?.revision, 1);
        registry.change("new.mulan", Some(false))?;
        registry.change("new.yehang", None)?;
        registry.follow_theme = true;
        settings.set("skinPlugins", serde_json::to_value(&registry)?)?;
        let saved = store.save_settings(&settings, settings.revision)?;
        let (restarted, available) = load(&store, &exe)?;
        assert_eq!(catalog, available);
        assert_eq!(restarted.revision, saved.revision);
        assert_eq!(SkinRegistry::from_settings(&restarted), registry);
        Ok(())
    }

    #[test]
    fn upgrade_keeps_legacy_install_and_skips_damaged_resources() -> anyhow::Result<()> {
        let temp = tempfile::tempdir()?;
        let (store, exe, skins) = setup(temp.path())?;
        let mut local = SkinPackage::parse(&fs::read(skins.join("mulan.json"))?)?;
        local.version = "0.1.0".into();
        local.name = "Custom".into();
        let mut registry = SkinRegistry::default();
        registry.install(&serde_json::to_vec(&local)?)?;
        registry.select(&local.id)?;
        let mut settings = store.load_settings()?;
        settings.set("skinPlugins", serde_json::to_value(&registry)?)?;
        store.save_settings(&settings, settings.revision)?;
        fs::write(skins.join("qingyu.json"), b"{")?;
        fs::remove_file(skins.join("yehang.json"))?;
        fs::write(skins.join("extra.json"), serde_json::to_vec(&local)?)?;
        let loaded = SkinRegistry::from_settings(&startup_settings(&store, &exe)?);
        assert_eq!(*loaded.current(), local);
        assert_eq!(loaded.packages.len(), 2);
        assert_eq!(loaded.packages[1].package.id, "new.zhuxu");
        Ok(())
    }
}
