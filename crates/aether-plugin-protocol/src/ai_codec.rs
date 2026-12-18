//! AI 格式适配只处理数据，不持有凭据或发起网络调用。
use serde::{Deserialize, Serialize};

pub const MAX_CODEC_BYTES: usize = 4 * 1024 * 1024;
pub const CODEC_CHUNK_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contribution {
    pub id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Claude,
    Openai,
    Ollama,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    Request,
    Response,
    Models,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompletionInput {
    pub model: String,
    pub system: String,
    pub user: String,
}

/// 同一事务的输入 / 输出按顺序累计，长度与偏移在分配前检查。
#[derive(Default)]
pub struct Buffer(Vec<u8>);

impl Buffer {
    pub fn append(&mut self, offset: u32, bytes: &[u8]) -> Result<(), &'static str> {
        if offset as usize != self.0.len()
            || bytes.len() > CODEC_CHUNK_BYTES
            || self.0.len() + bytes.len() > MAX_CODEC_BYTES
        {
            return Err("Invalid AI codec chunk or byte budget");
        }
        self.0.extend_from_slice(bytes);
        Ok(())
    }

    pub fn finish(self) -> Vec<u8> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::{
        Envelope, HostRequest, IPC_PROTOCOL_VERSION, IpcMessage, PluginEvent, encode_frame,
    };

    #[test]
    fn ordered_chunks_accept_exact_budget_and_reject_gaps_without_mutation() {
        let mut buffer = Buffer::default();
        let chunk = vec![255; CODEC_CHUNK_BYTES];
        assert!(buffer.append(1, &chunk).is_err());
        assert!(buffer.append(0, &vec![0; CODEC_CHUNK_BYTES + 1]).is_err());
        for offset in (0..MAX_CODEC_BYTES).step_by(CODEC_CHUNK_BYTES) {
            buffer.append(offset as u32, &chunk).unwrap();
        }
        assert!(buffer.append(MAX_CODEC_BYTES as u32, &[0]).is_err());
        assert_eq!(buffer.finish(), vec![255; MAX_CODEC_BYTES]);
    }

    #[test]
    fn codec_frames_keep_existing_frame_budget_and_validate_ranges_and_errors() {
        let frame = |message| {
            encode_frame(&Envelope {
                protocol_version: IPC_PROTOCOL_VERSION,
                instance_id: "codec-test".into(),
                epoch: 1,
                sequence: 1,
                message,
            })
        };
        assert!(
            frame(IpcMessage::Plugin(PluginEvent::AiCodecChunk {
                request_id: 1,
                offset: 0,
                bytes: vec![255; CODEC_CHUNK_BYTES],
                complete: true,
            }))
            .unwrap()
            .len()
                < crate::ipc::MAX_IPC_FRAME_BYTES
        );
        for (id, offset, size) in [
            (0, 0, 1),
            (1, 0, CODEC_CHUNK_BYTES + 1),
            (1, MAX_CODEC_BYTES as u32, 1),
        ] {
            assert!(
                frame(IpcMessage::Host(HostRequest::AiCodecChunk {
                    request_id: id,
                    offset,
                    bytes: vec![0; size]
                }))
                .is_err()
            );
        }
        for message in [String::new(), "x".repeat(4097)] {
            assert!(
                frame(IpcMessage::Plugin(PluginEvent::AiCodecError {
                    request_id: 1,
                    message
                }))
                .is_err()
            );
        }
        assert!(
            frame(IpcMessage::Host(HostRequest::AiCodecFinish {
                request_id: 0
            }))
            .is_err()
        );
    }
}
