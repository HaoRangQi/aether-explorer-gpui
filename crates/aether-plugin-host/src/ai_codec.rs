use super::{Component, HostRequest, HostState, INVOCATION_FUEL, Linker, PluginEvent, Store};
use aether_plugin_protocol::ai_codec::{
    Buffer, CODEC_CHUNK_BYTES, MAX_CODEC_BYTES, Operation, Provider,
};

pub(super) mod bindings {
    wasmtime::component::bindgen!({path: "../../sdk/aether-plugin-sdk/wit-v05", world: "ai-codec"});
}

pub(super) fn run(
    mut store: Store<HostState>,
    component: &Component,
    linker: &Linker<HostState>,
) -> anyhow::Result<()> {
    let guest = bindings::AiCodec::instantiate(&mut store, component, linker)?;
    guest.call_activate(&mut store)?;
    store.data_mut().send(PluginEvent::Ready)?;
    let mut pending = None;
    loop {
        match store.data_mut().receive()? {
            HostRequest::AiCodecBegin {
                request_id,
                provider,
                operation,
            } if pending.is_none() => {
                pending = Some((request_id, provider, operation, Buffer::default()));
            }
            HostRequest::AiCodecChunk {
                request_id,
                offset,
                bytes,
            } => {
                let (id, _, _, buffer) = pending
                    .as_mut()
                    .ok_or_else(|| anyhow::anyhow!("AI codec input without begin"))?;
                anyhow::ensure!(*id == request_id, "AI codec request changed");
                buffer.append(offset, &bytes).map_err(anyhow::Error::msg)?;
            }
            HostRequest::AiCodecFinish { request_id } => {
                let (id, provider, operation, buffer) = pending
                    .take()
                    .ok_or_else(|| anyhow::anyhow!("AI codec finish without begin"))?;
                anyhow::ensure!(id == request_id, "AI codec request changed");
                let provider = match provider {
                    Provider::Claude => bindings::Provider::Claude,
                    Provider::Openai => bindings::Provider::Openai,
                    Provider::Ollama => bindings::Provider::Ollama,
                };
                let operation = match operation {
                    Operation::Request => bindings::Operation::Request,
                    Operation::Response => bindings::Operation::Response,
                    Operation::Models => bindings::Operation::Models,
                };
                store.set_fuel(INVOCATION_FUEL)?;
                match guest.call_transform(&mut store, provider, operation, &buffer.finish())? {
                    Ok(bytes) => {
                        anyhow::ensure!(
                            bytes.len() <= MAX_CODEC_BYTES,
                            "AI codec output exceeds 4 MiB"
                        );
                        if bytes.is_empty() {
                            store.data_mut().send(PluginEvent::AiCodecChunk {
                                request_id: id,
                                offset: 0,
                                bytes,
                                complete: true,
                            })?;
                        } else {
                            let chunks = bytes.chunks(CODEC_CHUNK_BYTES);
                            let count = chunks.len();
                            for (index, chunk) in chunks.enumerate() {
                                store.data_mut().send(PluginEvent::AiCodecChunk {
                                    request_id: id,
                                    offset: (index * CODEC_CHUNK_BYTES) as u32,
                                    bytes: chunk.to_vec(),
                                    complete: index + 1 == count,
                                })?;
                            }
                        }
                    }
                    Err(message) => {
                        let mut end = message.len().min(4096);
                        while !message.is_char_boundary(end) {
                            end -= 1;
                        }
                        store.data_mut().send(PluginEvent::AiCodecError {
                            request_id: id,
                            message: if end == 0 {
                                "AI codec failed".into()
                            } else {
                                message[..end].into()
                            },
                        })?;
                    }
                }
            }
            HostRequest::Shutdown => return Ok(guest.call_deactivate(&mut store)?),
            _ => anyhow::bail!("unexpected AI codec component request"),
        }
    }
}
