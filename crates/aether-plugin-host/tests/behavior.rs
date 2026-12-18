use aether_core::{Store, plugins::PluginSource};
use aether_plugin_protocol::behavior::{Target, Value};
use aether_plugin_runtime::{behavior::Plan, installation::PluginService};
use std::sync::Arc;

#[test]
#[ignore = "requires packaged API 0.4 components"]
fn compose_replace_proxy_unwind_and_revoke() {
    let dir = tempfile::tempdir().unwrap();
    let service = PluginService::new(
        Arc::new(Store::open_memory().unwrap()),
        dir.path().join("packages"),
        env!("CARGO_BIN_EXE_aether-plugin-host").into(),
    );
    for var in ["AETHER_DUSK_PACKAGE", "AETHER_SOFTEN_PACKAGE"] {
        let bytes = std::fs::read(std::env::var_os(var).unwrap()).unwrap();
        let plan = service
            .review_install_enabled(&bytes, PluginSource::Local)
            .unwrap();
        service.install_reviewed(&plan).unwrap();
    }
    let plan = |target| Plan::resolve(&service.store.load_code_plugins().unwrap(), target).unwrap();
    let mut window = service
        .open_behavior(&plan(Target::WindowMaterial), || false)
        .unwrap();
    let base = Value::Window {
        effect: 0,
        radius: 18,
    };
    assert_eq!(
        window
            .invoke(
                true,
                base,
                |_| panic!("replacement must skip default"),
                || false
            )
            .unwrap(),
        Value::Window {
            effect: 1,
            radius: 22
        }
    );
    let old = plan(Target::SurfaceStyle);
    let mut surface = service.open_behavior(&old, || false).unwrap();
    let style = |strength, brightness, saturation, rim| Value::Surface {
        strength,
        dispersion: 3,
        saturation,
        brightness,
        rim,
    };
    let input = style(42, 100, 105, 12);
    assert!(surface.invoke(false, base, |v| v, || false).is_err());
    assert!(surface.invoke(false, input, |v| v, || true).is_err());
    assert_eq!(
        surface
            .invoke(
                false,
                input,
                |v| {
                    assert_eq!(v, style(21, 100, 105, 12));
                    v
                },
                || false
            )
            .unwrap(),
        style(21, 100, 105, 12)
    );
    assert_eq!(
        surface
            .invoke(true, input, |_| panic!("proxy finished"), || false)
            .unwrap(),
        style(21, 78, 85, 10)
    );
    service
        .change(|r| r.set_enabled("sample.dusk", false))
        .unwrap();
    assert!(window.invoke(true, base, |v| v, || false).is_err());
    assert!(surface.invoke(true, input, |v| v, || false).is_err());
    assert!(service.open_behavior(&old, || false).is_err());
    let mut remaining = service
        .open_behavior(&plan(Target::WindowMaterial), || false)
        .unwrap();
    assert_eq!(
        remaining.invoke(true, base, |v| v, || false).unwrap(),
        Value::Window {
            effect: 0,
            radius: 26
        }
    );
    service
        .change(|r| r.set_enabled("sample.soften", false))
        .unwrap();
    assert!(
        Plan::resolve(
            &service.store.load_code_plugins().unwrap(),
            Target::WindowMaterial
        )
        .is_none()
    );
}
