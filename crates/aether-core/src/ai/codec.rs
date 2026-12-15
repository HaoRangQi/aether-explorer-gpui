//! 可选的格式适配会话；网络、凭据和计划验证仍由 AI 服务持有。
use crate::{CancelToken, Result};
pub use aether_plugin_protocol::ai_codec::{
    Operation as CodecOperation, Provider as CodecProvider,
};

pub trait AiCodec: Send + Sync {
    fn transform(
        &self,
        provider: CodecProvider,
        operation: CodecOperation,
        input: &[u8],
        cancel: &CancelToken,
    ) -> Result<Vec<u8>>;
}

pub trait AiCodecFactory: Send + Sync {
    /// None 表示未选择插件；已选择的插件启动失败必须返回 Err。
    fn open(&self, cancel: &CancelToken) -> Result<Option<Box<dyn AiCodec>>>;
}
