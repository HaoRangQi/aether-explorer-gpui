use super::{
    Component, HostRequest, HostState, INVOCATION_FUEL, Linker, PluginErrorCode, PluginEvent, Store,
};
use aether_plugin_protocol::{MAX_RENAME_FILES, ipc::RenameCandidate};

wasmtime::component::bindgen!({path:"../../sdk/aether-plugin-sdk/wit-v07",world:"rename-plugin"});

pub(super) fn run(
    mut store: Store<HostState>,
    component: &Component,
    linker: &Linker<HostState>,
) -> anyhow::Result<()> {
    // 不链接文件 broker；WIT 只暴露临时标识与叶名。
    let guest = RenamePlugin::instantiate(&mut store, component, linker)?;
    store.data_mut().send(PluginEvent::Ready)?;
    loop {
        match store.data_mut().receive()? {
            HostRequest::Shutdown => return Ok(()),
            HostRequest::InvokeCommand {
                request_id,
                handler,
                input,
            } => {
                anyhow::ensure!(
                    (1..=MAX_RENAME_FILES).contains(&input.selected_files.len()),
                    "invalid rename selection"
                );
                let files = input
                    .selected_files
                    .into_iter()
                    .map(|f| SelectedName {
                        token: f.file_token,
                        display_name: f.display_name,
                    })
                    .collect::<Vec<_>>();
                store.set_fuel(INVOCATION_FUEL)?;
                match guest.call_propose(&mut store, &handler, &files)? {
                    Ok(changes) if (1..=files.len()).contains(&changes.len()) => {
                        let changes = changes
                            .into_iter()
                            .map(|c| RenameCandidate {
                                file_token: c.token,
                                new_name: c.new_name,
                            })
                            .collect();
                        store.data_mut().send(PluginEvent::RenameProposals {
                            request_id,
                            changes,
                        })?;
                        store
                            .data_mut()
                            .send(PluginEvent::Completed { request_id })?;
                    }
                    result => {
                        let message = result
                            .err()
                            .filter(|e| (1..=4096).contains(&e.len()))
                            .unwrap_or_else(|| "Invalid rename proposal".into());
                        store.data_mut().send(PluginEvent::Failed {
                            request_id,
                            code: PluginErrorCode::Failed,
                            message,
                        })?;
                    }
                }
            }
            _ => anyhow::bail!("unexpected rename plugin request"),
        }
    }
}
