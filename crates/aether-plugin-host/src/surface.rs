use super::{Component, HostRequest, HostState, INVOCATION_FUEL, Linker, PluginEvent, Store};

// 生成的调用还携带实例和 Store，保留已发布的 WIT 参数顺序。
#[allow(clippy::too_many_arguments)]
pub(super) mod bindings {
    wasmtime::component::bindgen!({
        path: "../../sdk/aether-plugin-sdk/wit-v03",
        world: "surface-plugin",
    });
}

pub(super) fn run(
    mut store: Store<HostState>,
    component: &Component,
    linker: &Linker<HostState>,
) -> anyhow::Result<()> {
    let guest = bindings::SurfacePlugin::instantiate(&mut store, component, linker)?;
    guest.call_activate(&mut store)?;
    store.data_mut().send(PluginEvent::Ready)?;
    loop {
        store.set_fuel(INVOCATION_FUEL)?;
        match store.data_mut().receive()? {
            HostRequest::InvokeSurface { request_id, spec } => {
                let scale = f64::from(spec.scale) / 1e6;
                let values = guest.call_field(
                    &mut store,
                    f64::from(spec.width) / scale,
                    f64::from(spec.height) / scale,
                    f64::from(spec.radius) / 1e6,
                    f64::from(spec.range) / 1e6,
                    &spec.axis(spec.width),
                    &spec.axis(spec.height),
                )?;
                store
                    .data_mut()
                    .send(PluginEvent::Surface { request_id, values })?;
            }
            HostRequest::Shutdown => return Ok(guest.call_deactivate(&mut store)?),
            _ => anyhow::bail!("unexpected surface component request"),
        }
    }
}
