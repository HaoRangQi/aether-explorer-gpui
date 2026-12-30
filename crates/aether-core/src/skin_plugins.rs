//! 兼容原有调用路径；仅在这里连接应用设置与独立的皮肤协议。
pub use aether_skin::*;
impl SkinSettings for crate::Settings {
    fn skin_plugins(&self) -> Option<&serde_json::Value> {
        self.values.get("skinPlugins")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Result, Settings};
    const SAMPLE: &[u8] = include_bytes!("../../../plugins/skins/mulan.json");
    #[test]
    fn lifecycle_and_external_default() -> Result<()> {
        let mut r = SkinRegistry::default();
        let mut clone = default_package().clone();
        clone.id = "new.clone".into();
        r.install(&serde_json::to_vec(&clone)?)?;
        r.install(SAMPLE)?;
        r.install(include_bytes!("../tests/fixtures/legacy-skin-v1.json"))?;
        assert_eq!(r.current(), default_package());
        r.select("new.clone")?;
        assert_eq!(r.current().contributes, default_package().contributes);
        r.select("new.mulan")?;
        r.install(SAMPLE)?;
        assert!(r.current().contributes.skin.layout.stack);
        let mut s = Settings::default();
        s.set("skinPlugins", serde_json::to_value(&r)?)?;
        assert_eq!(SkinRegistry::from_settings(&s), r);
        r.change("new.mulan", Some(false))?;
        assert_eq!(r.current(), default_package());
        assert!(r.select("new.mulan").is_err());
        r.change("new.mulan", Some(true))?;
        r.select("new.mulan")?;
        r.change("new.mulan", None)?;
        assert_eq!(r.current(), default_package());
        Ok(())
    }
    #[test]
    fn targeted_update_and_explicit_restore_preserve_source_boundaries() -> Result<()> {
        let mut registry = SkinRegistry::default();
        let p = SkinPackage::parse(SAMPLE)?;
        registry.restore_bundled(&p)?;
        assert!(registry.is_bundled(&p.id));
        let original = registry.clone();
        let mut other = p.clone();
        other.id = "other.theme".into();
        assert!(
            registry
                .install_for(&serde_json::to_vec(&other)?, Some(&p.id))
                .is_err()
        );
        assert!(registry.restore_bundled(&p).is_err());
        assert_eq!(registry, original);
        let (imported, warnings) =
            Settings::from_legacy(&serde_json::json!({"skinPlugins": registry}))?;
        assert!(!warnings.is_empty());
        assert!(!SkinRegistry::from_settings(&imported).is_bundled(&p.id));
        registry.install_for(SAMPLE, Some(&p.id))?;
        assert!(!registry.is_bundled(&p.id));
        registry.change(&p.id, None)?;
        assert!(registry.install_for(SAMPLE, Some(&p.id)).is_err());
        assert!(!registry.sync_bundled(&p.id, SAMPLE)?);
        registry.restore_bundled(&p)?;
        assert!(registry.is_bundled(&p.id));
        assert_eq!(registry.current(), default_package());
        Ok(())
    }

    #[test]
    fn bundled_upgrade_preserves_preferences_and_manual_replacement() -> Result<()> {
        let mut registry = SkinRegistry::default();
        let mut package = SkinPackage::parse(SAMPLE)?;
        let id = "new.mulan";
        assert!(registry.sync_bundled(id, SAMPLE)?);
        registry.select(id)?;
        registry.packages[0].vertical = Some(true);
        registry.follow_theme = true;
        for revision in ["1.9.0", "1.10.0"] {
            package.version = revision.into();
            assert!(registry.sync_bundled(id, &serde_json::to_vec(&package)?)?);
            assert_eq!(*registry.current(), package);
            assert!(registry.follow_theme);
            assert_eq!(registry.packages[0].vertical, Some(true));
        }
        assert!(!registry.sync_bundled(id, SAMPLE)?);
        registry.change(id, Some(false))?;
        package.version = "2.0.0".into();
        assert!(registry.sync_bundled(id, &serde_json::to_vec(&package)?)?);
        assert!(!registry.packages[0].enabled);
        registry.install(SAMPLE)?;
        assert!(!registry.sync_bundled(id, &serde_json::to_vec(&package)?)?);
        assert_eq!(registry.packages[0].package, SkinPackage::parse(SAMPLE)?);
        registry.change(id, None)?;
        assert!(!registry.sync_bundled(id, SAMPLE)?);
        registry.install(SAMPLE)?;
        assert_eq!(registry.packages.len(), 1);
        Ok(())
    }

    #[test]
    fn invalid_or_over_capacity_bundle_leaves_registry_unchanged() -> Result<()> {
        let mut registry = SkinRegistry::default();
        assert!(registry.sync_bundled("new.qingyu", SAMPLE).is_err());
        let mut package = SkinPackage::parse(SAMPLE)?;
        for i in 0..MAX_PACKAGES {
            package.id = format!("user.skin{i}");
            registry.install(&serde_json::to_vec(&package)?)?;
        }
        let saved = registry.clone();
        assert!(
            registry
                .sync_bundled(&package.id, &serde_json::to_vec(&package)?)
                .is_err()
        );
        assert!(!registry.sync_bundled("new.mulan", SAMPLE)?);
        assert_eq!(registry, saved);
        registry.change(&package.id, None)?;
        assert!(registry.sync_bundled("new.mulan", SAMPLE)?);
        Ok(())
    }

    #[test]
    fn invalid_update_is_atomic() -> Result<()> {
        let mut r = SkinRegistry::default();
        r.install(SAMPLE)?;
        r.select("new.mulan")?;
        let saved = r.clone();
        for (path, value) in [
            ("/geometry/gap", serde_json::json!(255)),
            ("/layout/navigation/1", serde_json::json!("tabs")),
            ("/banner", serde_json::json!("<script/>")),
            ("/light/ink", serde_json::json!("#E7DFFF")),
            ("/dark", serde_json::Value::Null),
        ] {
            let mut v: serde_json::Value = serde_json::from_slice(SAMPLE)?;
            *v["contributes"]["skin"].pointer_mut(path).unwrap() = value;
            assert!(r.install(&serde_json::to_vec(&v)?).is_err());
            assert_eq!(r, saved);
        }
        assert!(r.install(&vec![0; MAX_BYTES + 1]).is_err());
        assert!(r.install(&serde_json::to_vec(default_package())?).is_err());
        let mut v = serde_json::to_value(&r)?;
        v["packages"][0]["enabled"] = false.into();
        assert!(Settings::default().set("skinPlugins", v).is_err());
        Ok(())
    }
}
