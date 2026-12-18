use super::{Component, HostRequest, HostState, Linker, PluginEvent, Store};

wasmtime::component::bindgen!({
    path: "../../sdk/aether-plugin-sdk/wit-v06",
    world: "remote-visibility-plugin",
});

pub(super) fn run(
    mut store: Store<HostState>,
    component: &Component,
    linker: &Linker<HostState>,
) -> anyhow::Result<()> {
    let guest = RemoteVisibilityPlugin::instantiate(&mut store, component, linker)?;
    guest.call_activate(&mut store)?;
    store.data_mut().send(PluginEvent::Ready)?;
    loop {
        store.set_fuel(5_000_000)?;
        match store.data_mut().receive()? {
            HostRequest::InvokeRemoteVisibility {
                request_id,
                names,
                input,
                output,
            } => {
                let (forward, visible) = match output {
                    Some(result) => (
                        false,
                        guest.call_leave(&mut store, &names, &input, &result)?,
                    ),
                    None => match guest.call_enter(&mut store, &names, &input)? {
                        Decision::Forward(mask) => (true, mask),
                        Decision::Finish(mask) => (false, mask),
                    },
                };
                anyhow::ensure!(
                    visible.len() == names.len(),
                    "invalid remote visibility mask length"
                );
                store.data_mut().send(PluginEvent::RemoteVisibility {
                    request_id,
                    forward,
                    visible,
                })?;
            }
            HostRequest::Shutdown => return Ok(guest.call_deactivate(&mut store)?),
            _ => anyhow::bail!("unexpected remote visibility request"),
        }
    }
}
