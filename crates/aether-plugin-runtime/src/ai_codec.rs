//! 每次 AI 操作固定一个已审阅的版本；失败不会回退到宿主适配。
use crate::{installation::PluginService, session::Session};
use aether_core::{
    CancelToken, Result,
    ai::{AiCodec, AiCodecFactory, CodecOperation, CodecProvider},
};
use aether_plugin_protocol::AI_CODEC_API_VERSION;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

struct Codec(Arc<Session>);

impl AiCodecFactory for PluginService {
    fn open(&self, cancel: &CancelToken) -> Result<Option<Box<dyn AiCodec>>> {
        cancel.check()?;
        let registry = self.store.load_code_plugins()?;
        let Some(plugin) = registry
            .installed
            .iter()
            .find(|p| p.enabled && p.manifest.contributes.ai_codec.is_some())
        else {
            return Ok(None);
        };
        let session = self.open_session(
            &plugin.package_hash,
            AI_CODEC_API_VERSION,
            Instant::now() + Duration::from_secs(30),
            || cancel.is_cancelled(),
        )?;
        Ok(Some(Box::new(Codec(session))))
    }
}

impl AiCodec for Codec {
    fn transform(
        &self,
        provider: CodecProvider,
        operation: CodecOperation,
        input: &[u8],
        cancel: &CancelToken,
    ) -> Result<Vec<u8>> {
        cancel.check()?;
        let result = self
            .0
            .codec(provider, operation, input, || cancel.is_cancelled());
        cancel.check()?;
        result
    }
}
