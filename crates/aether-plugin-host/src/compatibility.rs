//! 使用运行时同一套 Wasmtime 绑定做预链接。没有 Store、实例、activate 或文件代理请求。
use super::{
    HostState, Plugin, PluginPre, ai_codec, archive, behavior, engine, remote_visibility, rename,
    surface,
};
use aether_plugin_protocol::{
    self as protocol,
    package::{MAX_PACKAGE_BYTES, PluginBundle},
};
use anyhow::{Context, Result, bail};
use std::{fs::File, io::Read, path::Path};
use wasmtime::component::{Component, HasSelf, Linker};

fn preflight(component: &Component, api: &str) -> Result<()> {
    let mut linker = Linker::<HostState>::new(component.engine());
    wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;
    match api {
        protocol::RENAME_API_VERSION => {
            rename::RenamePluginPre::new(linker.instantiate_pre(component)?)?;
        }
        protocol::REMOTE_BEHAVIOR_API_VERSION => {
            remote_visibility::RemoteVisibilityPluginPre::new(linker.instantiate_pre(component)?)?;
        }
        protocol::AI_CODEC_API_VERSION => {
            ai_codec::bindings::AiCodecPre::new(linker.instantiate_pre(component)?)?;
        }
        protocol::BEHAVIOR_PLUGIN_API_VERSION => {
            behavior::BehaviorPluginPre::new(linker.instantiate_pre(component)?)?;
        }
        protocol::SURFACE_PLUGIN_API_VERSION => {
            surface::bindings::SurfacePluginPre::new(linker.instantiate_pre(component)?)?;
        }
        v if v.starts_with("0.2.") => {
            archive::ArchivePlugin::add_to_linker::<_, HasSelf<_>>(&mut linker, |s| s)?;
            archive::ArchivePluginPre::new(linker.instantiate_pre(component)?)?;
        }
        v if v.starts_with("0.1.") => {
            Plugin::add_to_linker::<_, HasSelf<_>>(&mut linker, |s| s)?;
            PluginPre::new(linker.instantiate_pre(component)?)?;
        }
        _ => bail!("Unsupported API {api}"),
    }
    Ok(())
}

pub(super) fn check_package(path: &Path) -> Result<()> {
    let mut bytes = Vec::new();
    let file = File::open(path).with_context(|| format!("Cannot open {}", path.display()))?;
    if !file.metadata()?.is_file() {
        bail!("Expected a regular .aether-plugin file");
    }
    file.take(MAX_PACKAGE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let bundle = PluginBundle::parse(&bytes)?;
    let manifest = &bundle.manifest;
    let component = Component::from_binary(&engine()?, &bundle.component)?;
    preflight(&component, &manifest.api_version).with_context(|| {
        format!(
            "Incompatible component for {} (API {})",
            manifest.id, manifest.api_version
        )
    })?;
    println!(
        "compatible {} {} host={} api={} capabilities={} (prelinked, not activated)",
        manifest.id,
        manifest.version,
        env!("CARGO_PKG_VERSION"),
        manifest.api_version,
        serde_json::to_string(&manifest.capabilities)?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_empty_component_cannot_implement_any_supported_world() {
        let component = Component::new(&engine().unwrap(), "(component)").unwrap();
        for api in [
            "0.1.0", "0.2.0", "0.3.0", "0.4.0", "0.5.0", "0.6.0", "0.7.0", "0.8.0",
        ] {
            assert!(preflight(&component, api).is_err(), "{api}");
        }
    }
}
