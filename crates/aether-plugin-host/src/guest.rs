use super::{HostState, Plugin, aether, archive};
use aether_plugin_protocol::ipc::{CommandInput, PluginErrorCode};
use wasmtime::{
    Store,
    component::{Component, HasSelf, Linker},
};

pub(super) struct GuestError {
    pub code: PluginErrorCode,
    pub message: String,
}

macro_rules! guest_error {
    ($error:expr, $types:path) => {{
        use $types as types;
        let error = $error;
        GuestError {
            code: match error.code {
                types::ErrorCode::Cancelled => PluginErrorCode::Cancelled,
                types::ErrorCode::PermissionDenied => PluginErrorCode::PermissionDenied,
                types::ErrorCode::FileChanged => PluginErrorCode::FileChanged,
                types::ErrorCode::FileUnavailable => PluginErrorCode::FileUnavailable,
                types::ErrorCode::ResourceLimit => PluginErrorCode::ResourceLimit,
                types::ErrorCode::Failed => PluginErrorCode::Failed,
            },
            message: error.message,
        }
    }};
}

pub(super) enum Guest {
    V01(Plugin),
    V02(archive::ArchivePlugin),
}

impl Guest {
    pub(super) fn instantiate(
        store: &mut Store<HostState>,
        component: &Component,
        linker: &mut Linker<HostState>,
        archive_api: bool,
    ) -> anyhow::Result<Self> {
        if archive_api {
            archive::ArchivePlugin::add_to_linker::<_, HasSelf<_>>(linker, |state| state)?;
            Ok(Self::V02(archive::ArchivePlugin::instantiate(
                store, component, linker,
            )?))
        } else {
            Plugin::add_to_linker::<_, HasSelf<_>>(linker, |state| state)?;
            Ok(Self::V01(Plugin::instantiate(store, component, linker)?))
        }
    }

    pub(super) fn activate(
        &self,
        store: &mut Store<HostState>,
    ) -> anyhow::Result<Result<(), GuestError>> {
        Ok(match self {
            Self::V01(guest) => guest
                .aether_plugin_extension()
                .call_activate(store)?
                .map_err(|error| guest_error!(error, aether::plugin::types)),
            Self::V02(guest) => guest
                .aether_plugin_extension()
                .call_activate(store)?
                .map_err(|error| guest_error!(error, archive::aether::plugin::types)),
        })
    }

    pub(super) fn invoke(
        &self,
        store: &mut Store<HostState>,
        request: u64,
        handler: &str,
        input: CommandInput,
    ) -> anyhow::Result<Result<(), GuestError>> {
        Ok(match self {
            Self::V01(guest) => guest
                .aether_plugin_extension()
                .call_invoke(store, handler, request, &super::command_context(input))?
                .map_err(|error| guest_error!(error, aether::plugin::types)),
            Self::V02(guest) => guest
                .aether_plugin_extension()
                .call_invoke(
                    store,
                    handler,
                    request,
                    &archive::aether::plugin::types::CommandContext {
                        pane_id: input.pane_id,
                        request_generation: input.request_generation,
                        selected_files: input
                            .selected_files
                            .into_iter()
                            .map(|file| archive::aether::plugin::types::SelectedFile {
                                token: file.file_token,
                                display_name: file.display_name,
                                size: file.size,
                            })
                            .collect(),
                    },
                )?
                .map_err(|error| guest_error!(error, archive::aether::plugin::types)),
        })
    }

    pub(super) fn invoke_archive(
        &self,
        store: &mut Store<HostState>,
        request: u64,
        handler: &str,
        output_token: String,
    ) -> anyhow::Result<Result<(), GuestError>> {
        Ok(match self {
            Self::V01(_) => Err(GuestError {
                code: PluginErrorCode::PermissionDenied,
                message: "API 0.1 has no archive write capability".into(),
            }),
            Self::V02(guest) => guest
                .aether_plugin_extension()
                .call_invoke_archive(
                    store,
                    handler,
                    request,
                    &archive::aether::plugin::types::ArchiveContext { output_token },
                )?
                .map_err(|error| guest_error!(error, archive::aether::plugin::types)),
        })
    }

    pub(super) fn deactivate(&self, store: &mut Store<HostState>) -> anyhow::Result<()> {
        match self {
            Self::V01(guest) => guest.aether_plugin_extension().call_deactivate(store)?,
            Self::V02(guest) => guest.aether_plugin_extension().call_deactivate(store)?,
        }
        Ok(())
    }
}
