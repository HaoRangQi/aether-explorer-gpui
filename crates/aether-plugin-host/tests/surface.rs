use aether_core::{Store, plugins::PluginSource};
use aether_plugin_protocol::ipc::{SURFACE_VALUES, SurfaceSpec};
use aether_plugin_runtime::installation::PluginService;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

#[test]
#[ignore = "requires two independent API 0.3 packages"]
fn different_components_produce_distinct_fields_in_the_same_host() {
    let dir = tempfile::tempdir().unwrap();
    let service = PluginService::new(
        Arc::new(Store::open_memory().unwrap()),
        dir.path().join("packages"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    );
    let open = |variable: &str| {
        let bytes = std::fs::read(std::env::var_os(variable).unwrap()).unwrap();
        let plan = service
            .review_install_enabled(&bytes, PluginSource::Local)
            .unwrap();
        let registry = service.install_reviewed(&plan).unwrap();
        service
            .open_surface(&registry.installed.last().unwrap().package_hash, || false)
            .unwrap()
    };
    let lens = open("AETHER_SURFACE_PACKAGE");
    let ripple = open("AETHER_RIPPLE_PACKAGE");
    let spec = SurfaceSpec {
        width: 600,
        height: 480,
        scale: 1_000_000,
        radius: 0,
        range: 750_000,
    };
    let first = lens
        .field(spec, Instant::now() + Duration::from_millis(250), || false)
        .unwrap();
    let other = ripple
        .field(spec, Instant::now() + Duration::from_millis(250), || false)
        .unwrap();
    assert_ne!(first, other);
    service
        .change(|r| r.set_enabled("example.refraction", false))
        .unwrap();
    assert_eq!(
        other,
        ripple
            .field(spec, Instant::now() + Duration::from_millis(250), || false)
            .unwrap()
    );
    assert!(
        ripple
            .field(
                SurfaceSpec { range: 0, ..spec },
                Instant::now() + Duration::from_millis(250),
                || false
            )
            .unwrap()
            .iter()
            .all(|&value| value == 0)
    );
}

#[test]
#[ignore = "requires a packaged API 0.3 component"]
fn reviewed_surface_is_reusable_and_revoked_on_disable() {
    let dir = tempfile::tempdir().unwrap();
    let service = PluginService::new(
        Arc::new(Store::open_memory().unwrap()),
        dir.path().join("packages"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    );
    let bytes = std::fs::read(std::env::var_os("AETHER_SURFACE_PACKAGE").unwrap()).unwrap();
    let plan = service
        .review_install_enabled(&bytes, PluginSource::Local)
        .unwrap();
    let registry = service.install_reviewed(&plan).unwrap();
    let plugin = &registry.installed[0];
    let start = Instant::now();
    let session = service
        .open_surface(&plugin.package_hash, || false)
        .unwrap();
    eprintln!("surface startup {:?}", start.elapsed());
    let spec = SurfaceSpec {
        width: 960,
        height: 80,
        scale: 1_000_000,
        radius: 16_000_000,
        range: 700_000,
    };
    let now = Instant::now();
    let field = session
        .field(spec, now + Duration::from_millis(250), || false)
        .unwrap();
    assert_eq!(field.len(), SURFACE_VALUES);
    assert!(field.iter().any(|&v| v > 0));
    let second = session
        .field(
            SurfaceSpec { range: 0, ..spec },
            now + Duration::from_millis(250),
            || false,
        )
        .unwrap();
    assert_ne!(field, second);
    eprintln!("two geometry calls {:?}", now.elapsed());
    assert!(session.field(spec, Instant::now(), || false).is_err());
    assert!(
        session
            .field(spec, Instant::now() + Duration::from_secs(1), || true)
            .is_err()
    );
    service
        .change(|r| r.set_enabled(&plugin.manifest.id, false))
        .unwrap();
    assert!(
        session
            .field(spec, Instant::now() + Duration::from_secs(1), || false)
            .is_err()
    );
    assert!(
        service
            .open_surface(&plugin.package_hash, || false)
            .is_err()
    );
    service
        .change(|r| r.set_enabled(&plugin.manifest.id, true))
        .unwrap();
    assert!(
        session
            .field(spec, Instant::now() + Duration::from_secs(1), || false)
            .is_err()
    );
}
