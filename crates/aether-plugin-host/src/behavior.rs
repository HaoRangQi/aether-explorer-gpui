use super::{Component, HostRequest, HostState, Linker, PluginEvent, Store};
use aether_plugin_protocol::behavior::Value as Wire;

wasmtime::component::bindgen!({
    path: "../../sdk/aether-plugin-sdk/wit-v04",
    world: "behavior-plugin",
});

impl From<Wire> for Value {
    fn from(value: Wire) -> Self {
        match value {
            Wire::Window { effect, radius } => Self::Window(WindowStyle { effect, radius }),
            Wire::Surface {
                strength,
                dispersion,
                saturation,
                brightness,
                rim,
            } => Self::Surface(SurfaceStyle {
                strength,
                dispersion,
                saturation,
                brightness,
                rim,
            }),
        }
    }
}

impl From<Value> for Wire {
    fn from(value: Value) -> Self {
        match value {
            Value::Window(WindowStyle { effect, radius }) => Self::Window { effect, radius },
            Value::Surface(SurfaceStyle {
                strength,
                dispersion,
                saturation,
                brightness,
                rim,
            }) => Self::Surface {
                strength,
                dispersion,
                saturation,
                brightness,
                rim,
            },
        }
    }
}

pub(super) fn run(
    mut store: Store<HostState>,
    component: &Component,
    linker: &Linker<HostState>,
) -> anyhow::Result<()> {
    let guest = BehaviorPlugin::instantiate(&mut store, component, linker)?;
    guest.call_activate(&mut store)?;
    store.data_mut().send(PluginEvent::Ready)?;
    loop {
        store.set_fuel(5_000_000)?;
        match store.data_mut().receive()? {
            HostRequest::InvokeBehavior {
                request_id,
                dark,
                input,
                output,
            } => {
                let (forward, value) = match output {
                    Some(result) => (
                        false,
                        guest.call_leave(&mut store, dark, input.into(), result.into())?,
                    ),
                    None => match guest.call_enter(&mut store, dark, input.into())? {
                        Decision::Forward(v) => (true, v),
                        Decision::Finish(v) => (false, v),
                    },
                };
                store.data_mut().send(PluginEvent::Behavior {
                    request_id,
                    forward,
                    value: value.into(),
                })?;
            }
            HostRequest::Shutdown => return Ok(guest.call_deactivate(&mut store)?),
            _ => anyhow::bail!("unexpected behavior component request"),
        }
    }
}
