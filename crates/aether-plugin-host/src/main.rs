use std::{
    io::{self, BufReader, BufWriter},
    path::PathBuf,
};

use aether_plugin_protocol::ipc::{
    CommandInput, Envelope, HostRequest, IpcMessage, MAX_FILE_CHUNK_BYTES, PluginErrorCode,
    PluginEvent, read_frame, write_frame,
};
use wasmtime::{
    Config, Engine, Store, StoreLimits, StoreLimitsBuilder,
    component::{Component, Linker, ResourceTable, bindgen},
};
use wasmtime_wasi::{WasiCtx, WasiCtxView, WasiView};

const MAX_GUEST_MEMORY_BYTES: usize = 256 * 1024 * 1024;
const INVOCATION_FUEL: u64 = 1_000_000_000;
const ARCHIVE_FUEL: u64 = 1_000_000_000_000;

mod ai_codec;
mod archive;
mod behavior;
mod compatibility;
mod guest;
mod remote_visibility;
mod rename;
mod surface;

bindgen!({
    path: "../aether-plugin-protocol/wit",
    world: "plugin",
});

struct HostState {
    input: BufReader<io::Stdin>,
    output: BufWriter<io::Stdout>,
    instance_id: String,
    epoch: u64,
    _plugin_id: String,
    outgoing_sequence: u64,
    incoming_sequence: u64,
    active_request: Option<u64>,
    archive_output: Option<String>,
    limits: StoreLimits,
    wasi: WasiCtx,
    resources: ResourceTable,
}

impl HostState {
    fn receive(&mut self) -> anyhow::Result<HostRequest> {
        let envelope = read_frame(&mut self.input)?
            .ok_or_else(|| anyhow::anyhow!("plugin supervisor closed the IPC stream"))?;
        self.validate_envelope(&envelope)?;
        match envelope.message {
            IpcMessage::Host(request) => Ok(request),
            IpcMessage::Plugin(_) => anyhow::bail!("unexpected plugin-directed IPC message"),
        }
    }

    fn validate_envelope(&mut self, envelope: &Envelope) -> anyhow::Result<()> {
        if envelope.instance_id != self.instance_id || envelope.epoch != self.epoch {
            anyhow::bail!("stale plugin instance or epoch");
        }
        if envelope.protocol_version != aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION {
            anyhow::bail!("unsupported plugin supervisor protocol version");
        }
        if envelope.epoch == 0
            || envelope.instance_id.is_empty()
            || envelope.instance_id.len() > 64
            || !envelope
                .instance_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            anyhow::bail!("invalid plugin supervisor instance metadata");
        }
        if Some(envelope.sequence) != self.incoming_sequence.checked_add(1) {
            anyhow::bail!("out-of-order plugin supervisor message");
        }
        self.incoming_sequence = envelope.sequence;
        Ok(())
    }

    fn send(&mut self, event: PluginEvent) -> anyhow::Result<()> {
        let outgoing_sequence = self
            .outgoing_sequence
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("plugin IPC sequence exhausted"))?;
        write_frame(
            &mut self.output,
            &Envelope {
                protocol_version: aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION,
                instance_id: self.instance_id.clone(),
                epoch: self.epoch,
                sequence: outgoing_sequence,
                message: IpcMessage::Plugin(event),
            },
        )?;
        self.outgoing_sequence = outgoing_sequence;
        Ok(())
    }

    fn error(
        code: PluginErrorCode,
        message: impl Into<String>,
    ) -> aether::plugin::types::PluginError {
        aether::plugin::types::PluginError {
            code: match code {
                PluginErrorCode::Cancelled => aether::plugin::types::ErrorCode::Cancelled,
                PluginErrorCode::PermissionDenied => {
                    aether::plugin::types::ErrorCode::PermissionDenied
                }
                PluginErrorCode::FileChanged => aether::plugin::types::ErrorCode::FileChanged,
                PluginErrorCode::FileUnavailable => {
                    aether::plugin::types::ErrorCode::FileUnavailable
                }
                PluginErrorCode::ResourceLimit => aether::plugin::types::ErrorCode::ResourceLimit,
                PluginErrorCode::Failed => aether::plugin::types::ErrorCode::Failed,
            },
            message: message.into(),
        }
    }

    fn complete(
        &mut self,
        request_id: u64,
        result: Result<(), guest::GuestError>,
    ) -> anyhow::Result<()> {
        self.active_request = None;
        self.archive_output = None;
        match result {
            Ok(()) => self.send(PluginEvent::Completed { request_id }),
            Err(error) => self.send(PluginEvent::Failed {
                request_id,
                code: error.code,
                message: error.message,
            }),
        }
    }
}

impl aether::plugin::host::Host for HostState {
    fn read_selected_file(
        &mut self,
        request_id: u64,
        file_token: String,
        offset: u64,
        max_bytes: u32,
    ) -> Result<aether::plugin::types::ReadChunk, aether::plugin::types::PluginError> {
        if self.active_request != Some(request_id)
            || self.archive_output.is_some()
            || file_token.is_empty()
            || file_token.len() > 128
            || max_bytes == 0
            || max_bytes > MAX_FILE_CHUNK_BYTES
        {
            return Err(Self::error(
                PluginErrorCode::PermissionDenied,
                "invalid or out-of-scope file read request",
            ));
        }
        self.send(PluginEvent::ReadSelectedFile {
            request_id,
            file_token,
            offset,
            max_bytes,
        })
        .map_err(|error| Self::error(PluginErrorCode::Failed, error.to_string()))?;
        match self
            .receive()
            .map_err(|error| Self::error(PluginErrorCode::Failed, error.to_string()))?
        {
            HostRequest::FileReadResult {
                request_id: returned_id,
                result,
            } if returned_id == request_id && result.bytes.len() <= max_bytes as usize => {
                Ok(aether::plugin::types::ReadChunk {
                    bytes: result.bytes,
                    end_of_file: result.end_of_file,
                })
            }
            HostRequest::Cancel {
                request_id: cancelled_id,
            } if cancelled_id == request_id => {
                Err(Self::error(PluginErrorCode::Cancelled, "request cancelled"))
            }
            HostRequest::FileReadError {
                request_id: returned_id,
                code,
                message,
            } if returned_id == request_id => Err(Self::error(code, message)),
            _ => Err(Self::error(
                PluginErrorCode::Failed,
                "unexpected supervisor response to file read",
            )),
        }
    }

    fn publish_progress(
        &mut self,
        progress: aether::plugin::types::Progress,
    ) -> Result<(), aether::plugin::types::PluginError> {
        if self.active_request != Some(progress.request_id) {
            return Err(Self::error(PluginErrorCode::Failed, "stale progress event"));
        }
        self.send(PluginEvent::Progress {
            request_id: progress.request_id,
            phase: progress.phase,
            completed: progress.completed,
            total: progress.total,
        })
        .map_err(|error| Self::error(PluginErrorCode::Failed, error.to_string()))?;
        Ok(())
    }

    fn publish_table(
        &mut self,
        request_id: u64,
        update: aether::plugin::types::TableUpdate,
    ) -> Result<(), aether::plugin::types::PluginError> {
        if self.active_request != Some(request_id) || self.archive_output.is_some() {
            return Err(Self::error(PluginErrorCode::Failed, "stale table event"));
        }
        self.send(PluginEvent::TableUpdate(
            aether_plugin_protocol::ipc::TableUpdate {
                title: update.title,
                columns: update
                    .columns
                    .into_iter()
                    .map(|column| aether_plugin_protocol::ipc::TableColumn {
                        id: column.id,
                        title: column.title,
                    })
                    .collect(),
                offset: update.offset,
                rows: update
                    .rows
                    .into_iter()
                    .map(|row| aether_plugin_protocol::ipc::TableRow {
                        id: row.id,
                        cells: row.cells,
                    })
                    .collect(),
                complete: update.complete,
            },
        ))
        .map_err(|error| Self::error(PluginErrorCode::Failed, error.to_string()))?;
        Ok(())
    }
}

impl aether::plugin::types::Host for HostState {}

impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.resources,
        }
    }
}

fn engine() -> anyhow::Result<Engine> {
    let mut config = Config::new();
    config.wasm_component_model(true).consume_fuel(true);
    Ok(Engine::new(&config)?)
}

fn run(component_path: PathBuf, expected_plugin_id: String) -> anyhow::Result<()> {
    let engine = engine()?;
    let component = Component::from_file(&engine, component_path)?;
    let mut input = BufReader::new(io::stdin());
    let output = BufWriter::new(io::stdout());
    let hello = read_frame(&mut input)?.ok_or_else(|| anyhow::anyhow!("missing plugin hello"))?;
    let (instance_id, epoch, plugin_id, api_version) = match hello.message {
        IpcMessage::Host(HostRequest::Hello { plugin_id })
            if hello.protocol_version == aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION
                && hello.epoch > 0
                && !hello.instance_id.is_empty()
                && hello.instance_id.len() <= 64
                && hello
                    .instance_id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                && plugin_id == expected_plugin_id =>
        {
            (
                hello.instance_id,
                hello.epoch,
                plugin_id,
                aether_plugin_protocol::PLUGIN_API_VERSION.into(),
            )
        }
        IpcMessage::Host(HostRequest::HelloApi {
            plugin_id,
            api_version,
        }) if plugin_id == expected_plugin_id => {
            (hello.instance_id, hello.epoch, plugin_id, api_version)
        }
        _ => anyhow::bail!("invalid plugin hello"),
    };
    if hello.sequence != 1 {
        anyhow::bail!("invalid initial IPC sequence");
    }
    let mut wasi = WasiCtx::builder();
    wasi.allow_tcp(false).allow_udp(false);
    let state = HostState {
        input,
        output,
        instance_id,
        epoch,
        _plugin_id: plugin_id,
        outgoing_sequence: 0,
        incoming_sequence: 1,
        active_request: None,
        archive_output: None,
        limits: StoreLimitsBuilder::new()
            .memory_size(MAX_GUEST_MEMORY_BYTES)
            .memories(1)
            .tables(8)
            .table_elements(10_000)
            .instances(16)
            .build(),
        wasi: wasi.build(),
        resources: ResourceTable::new(),
    };
    let mut linker = Linker::new(&engine);
    wasmtime_wasi::p2::add_to_linker_sync(&mut linker)?;
    let mut store = Store::new(&engine, state);
    store.limiter(|state| &mut state.limits);
    store.set_fuel(INVOCATION_FUEL)?;
    if api_version == aether_plugin_protocol::RENAME_API_VERSION {
        return rename::run(store, &component, &linker);
    }
    if api_version == aether_plugin_protocol::REMOTE_BEHAVIOR_API_VERSION {
        return remote_visibility::run(store, &component, &linker);
    }
    if api_version == aether_plugin_protocol::AI_CODEC_API_VERSION {
        return ai_codec::run(store, &component, &linker);
    }
    if api_version == aether_plugin_protocol::BEHAVIOR_PLUGIN_API_VERSION {
        return behavior::run(store, &component, &linker);
    }
    if api_version == aether_plugin_protocol::SURFACE_PLUGIN_API_VERSION {
        return surface::run(store, &component, &linker);
    }
    let bindings = guest::Guest::instantiate(
        &mut store,
        &component,
        &mut linker,
        api_version.starts_with("0.2."),
    )?;
    if let Err(error) = bindings.activate(&mut store)? {
        anyhow::bail!("plugin activation failed: {}", error.message);
    }
    store.data_mut().send(PluginEvent::Ready)?;
    loop {
        match store.data_mut().receive()? {
            HostRequest::InvokeCommand {
                request_id,
                handler,
                input,
            } => {
                store.data_mut().active_request = Some(request_id);
                store.set_fuel(INVOCATION_FUEL)?;
                let result = bindings.invoke(&mut store, request_id, &handler, input)?;
                store.data_mut().complete(request_id, result)?;
            }
            HostRequest::InvokeArchive {
                request_id,
                handler,
                output_token,
            } => {
                if request_id == 0 {
                    anyhow::bail!("invalid archive request identity");
                }
                store.data_mut().active_request = Some(request_id);
                store.data_mut().archive_output = Some(output_token.clone());
                store.set_fuel(ARCHIVE_FUEL)?;
                let result =
                    bindings.invoke_archive(&mut store, request_id, &handler, output_token)?;
                store.data_mut().complete(request_id, result)?;
            }
            HostRequest::Shutdown => {
                bindings.deactivate(&mut store)?;
                break;
            }
            HostRequest::Cancel { request_id } => {
                store.data_mut().send(PluginEvent::Failed {
                    request_id,
                    code: PluginErrorCode::Cancelled,
                    message: "there is no active invocation".into(),
                })?;
            }
            _ => {
                anyhow::bail!("unexpected supervisor request outside a host call");
            }
        }
    }
    Ok(())
}

fn command_context(input: CommandInput) -> aether::plugin::types::CommandContext {
    aether::plugin::types::CommandContext {
        pane_id: input.pane_id,
        request_generation: input.request_generation,
        selected_files: input
            .selected_files
            .into_iter()
            .map(|file| aether::plugin::types::SelectedFile {
                token: file.file_token,
                display_name: file.display_name,
                size: file.size,
            })
            .collect(),
    }
}

fn main() {
    let result = (|| {
        let mut args = std::env::args_os().skip(1);
        let component = args.next().map(PathBuf::from).ok_or_else(|| {
            anyhow::anyhow!("usage: aether-plugin-host <component.wasm> <plugin-id>")
        })?;
        if component.as_os_str() == "--check-package" {
            let path = args
                .next()
                .ok_or_else(|| anyhow::anyhow!("Expected a package path"))?;
            if args.next().is_some() {
                anyhow::bail!("unexpected package arguments");
            }
            return compatibility::check_package(std::path::Path::new(&path));
        }
        let plugin_id = args
            .next()
            .and_then(|id| id.into_string().ok())
            .ok_or_else(|| anyhow::anyhow!("plugin ID is required"))?;
        if args.next().is_some() {
            anyhow::bail!("unexpected helper arguments");
        }
        run(component, plugin_id)
    })();
    if let Err(error) = result {
        eprintln!("plugin host failed: {error:#}");
        std::process::exit(1);
    }
}
