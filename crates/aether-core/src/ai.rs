//! Model output is a proposal. Selection-bound plans and a separate explicit
//! confirmation authorize the same core operations used by manual actions.
mod codec;
pub mod magpie;
use crate::plans as plan;
pub use codec::*;
mod provider;
mod settings;
pub use plan::{
    ApprovedInputs, ConfirmedFilePlan as ConfirmedAiPlan, FilePlan as AiPlan, Numbering,
    PlanOperation as AiOperation, SortPreview, execute_plan, execute_plan_with_archive,
    execute_recorded_plan, execute_recorded_plan_with_archive, parse_plan,
};
pub use provider::*;
pub use settings::*;

use crate::{
    AppError, AppErrorKind, CancelToken, Result,
    secrets::{SecretChange, SecretId, SecretRead, SecretStore},
    storage::{Store, now_ms},
};
use serde_json::json;
use std::sync::Arc;

pub struct AiService {
    store: Arc<Store>,
    secrets: Arc<dyn SecretStore>,
    codec: Option<Arc<dyn AiCodecFactory>>,
}
impl AiService {
    pub fn new(store: Arc<Store>, secrets: Arc<dyn SecretStore>) -> Self {
        Self {
            store,
            secrets,
            codec: None,
        }
    }
    pub fn with_codec(
        store: Arc<Store>,
        secrets: Arc<dyn SecretStore>,
        codec: Arc<dyn AiCodecFactory>,
    ) -> Self {
        Self {
            store,
            secrets,
            codec: Some(codec),
        }
    }
    fn open_codec(&self, cancel: &CancelToken) -> Result<Option<Box<dyn AiCodec>>> {
        match &self.codec {
            Some(factory) => factory.open(cancel),
            None => Ok(None),
        }
    }
    pub fn providers(&self) -> Result<Vec<ProviderConfig>> {
        let settings = self.store.load_settings()?;
        let mut providers: Vec<ProviderConfig> = serde_json::from_value(
            settings
                .values
                .get("aiProviders")
                .cloned()
                .unwrap_or(json!([])),
        )?;
        providers.sort_by_key(|provider| provider.kind != ProviderKind::Ollama);
        Ok(providers)
    }
    pub fn save_provider(
        &self,
        mut provider: ProviderConfig,
        change: SecretChange,
    ) -> Result<ProviderConfig> {
        let _credentials = self
            .store
            .credential_operations
            .lock()
            .map_err(|_| AppError::internal("Credential lifecycle lock poisoned"))?;
        provider.validate()?;
        let mut settings = self.store.load_settings()?;
        let mut providers: Vec<ProviderConfig> = serde_json::from_value(
            settings
                .values
                .get("aiProviders")
                .cloned()
                .unwrap_or(json!([])),
        )?;
        let old = providers.iter().find(|p| p.id == provider.id);
        if !match old {
            Some(old) => old.revision == provider.revision,
            None => provider.revision == 0,
        } {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Provider changed; reload before saving",
            ));
        }
        let previous = old.and_then(|p| p.secret_id.clone());
        let mut prepared = None;
        if previous.is_some()
            && matches!(&change, SecretChange::Keep)
            && let Some(old) = old
            && (old.kind != provider.kind
                || old.endpoint(false)?.origin() != provider.endpoint(false)?.origin())
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Provider identity changed; enter a new API key or explicitly clear the saved credential",
            ));
        }
        match change {
            SecretChange::Keep => provider.secret_id = previous.clone(),
            SecretChange::Clear => provider.secret_id = None,
            SecretChange::Set(secret) => {
                let id = SecretId(format!(
                    "ai:{}:api-key:{}",
                    provider.id,
                    uuid::Uuid::new_v4()
                ));
                self.store.prepare_secret(&id)?;
                self.secrets.set(&id, &secret)?;
                match self.secrets.get(&id)? {
                    SecretRead::Available(value)
                        if value.expose_secret() == secret.expose_secret() => {}
                    _ => {
                        return Err(AppError::new(
                            AppErrorKind::Authentication,
                            "Credential read-back failed",
                        ));
                    }
                }
                provider.secret_id = Some(id.clone());
                prepared = Some(id);
            }
        }
        provider.revision += 1;
        providers.retain(|p| p.id != provider.id);
        providers.push(provider.clone());
        settings
            .values
            .insert("aiProviders".into(), serde_json::to_value(&providers)?);
        if settings.string("aiActiveProvider").is_empty() {
            settings
                .values
                .insert("aiActiveProvider".into(), json!(provider.id));
        }
        settings.validate()?;
        let payload = crate::storage::settings_io::payload(&settings)?;
        let revision = i64::try_from(settings.revision).map_err(|_| {
            AppError::new(
                AppErrorKind::ResourceLimit,
                "Settings revision is out of range",
            )
        })?;
        self.store.with_transaction(|tx|{
            if tx.execute("UPDATE settings SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",rusqlite::params![payload,now_ms(),revision])?!=1{return Err(AppError::new(AppErrorKind::Conflict,"Settings changed; reload before saving"));}
            if let Some(id)=&prepared{tx.execute("DELETE FROM credential_cleanup WHERE secret_id=?1",[&id.0])?;}
            if previous!=provider.secret_id && let Some(id)=&previous{tx.execute("INSERT OR IGNORE INTO credential_cleanup(secret_id,reason,created_at_ms) VALUES(?1,'superseded',?2)",rusqlite::params![id.0,now_ms()])?;}Ok(())
        })?;
        self.cleanup_credentials_locked()?;
        Ok(provider)
    }
    pub fn delete_provider(&self, id: &str) -> Result<()> {
        let _credentials = self
            .store
            .credential_operations
            .lock()
            .map_err(|_| AppError::internal("Credential lifecycle lock poisoned"))?;
        let mut settings = self.store.load_settings()?;
        let mut providers: Vec<ProviderConfig> = serde_json::from_value(
            settings
                .values
                .get("aiProviders")
                .cloned()
                .unwrap_or(json!([])),
        )?;
        let secret = providers
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.secret_id.clone());
        providers.retain(|p| p.id != id);
        settings
            .values
            .insert("aiProviders".into(), serde_json::to_value(providers)?);
        if settings.string("aiActiveProvider") == id {
            settings.values.insert("aiActiveProvider".into(), json!(""));
        }
        let payload = crate::storage::settings_io::payload(&settings)?;
        let revision = i64::try_from(settings.revision).map_err(|_| {
            AppError::new(
                AppErrorKind::ResourceLimit,
                "Settings revision is out of range",
            )
        })?;
        self.store.with_transaction(|tx|{
            if tx.execute("UPDATE settings SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",rusqlite::params![payload,now_ms(),revision])?!=1{return Err(AppError::new(AppErrorKind::Conflict,"Settings changed"));}
            if let Some(id)=&secret{tx.execute("INSERT OR IGNORE INTO credential_cleanup(secret_id,reason,created_at_ms) VALUES(?1,'deleted',?2)",rusqlite::params![id.0,now_ms()])?;}Ok(())
        })?;
        self.cleanup_credentials_locked()
    }
    pub fn cleanup_credentials(&self) -> Result<()> {
        let _credentials = self
            .store
            .credential_operations
            .lock()
            .map_err(|_| AppError::internal("Credential lifecycle lock poisoned"))?;
        self.cleanup_credentials_locked()
    }
    fn cleanup_credentials_locked(&self) -> Result<()> {
        let referenced: std::collections::HashSet<_> = self
            .providers()?
            .into_iter()
            .filter_map(|p| p.secret_id)
            .collect();
        for row in self.store.credential_cleanup()? {
            if !row.secret_id.0.starts_with("ai:") || referenced.contains(&row.secret_id) {
                continue;
            }
            self.secrets.delete(&row.secret_id)?;
            self.store.finish_secret_cleanup(&row.secret_id)?;
        }
        Ok(())
    }
    fn validate_credential_binding(&self, provider: &ProviderConfig) -> Result<()> {
        if let Some(id) = &provider.secret_id {
            let old = self
                .providers()?
                .into_iter()
                .find(|p| p.id == provider.id)
                .ok_or_else(|| {
                    AppError::new(
                        AppErrorKind::Authentication,
                        "Save this provider before using its credential",
                    )
                })?;
            if old.secret_id.as_ref() != Some(id)
                || old.kind != provider.kind
                || old.endpoint(false)?.origin() != provider.endpoint(false)?.origin()
            {
                return Err(AppError::new(
                    AppErrorKind::Conflict,
                    "Saved API key belongs to a different provider identity; save a new key or clear it",
                ));
            }
        }
        Ok(())
    }
    pub fn models(&self, provider: &ProviderConfig, cancel: &CancelToken) -> Result<Vec<String>> {
        self.validate_credential_binding(provider)?;
        let codec = self.open_codec(cancel)?;
        provider::models(provider, self.secrets.as_ref(), cancel, codec.as_deref())
    }
    /// 草稿刷新不写入配置或钥匙串；保留凭据时必须验证服务身份。
    pub fn draft_models(
        &self,
        provider: &ProviderConfig,
        change: SecretChange,
        cancel: &CancelToken,
    ) -> Result<Vec<String>> {
        match change {
            SecretChange::Keep => self.models(provider, cancel),
            SecretChange::Clear => provider::models_with_key(
                provider,
                None,
                cancel,
                self.open_codec(cancel)?.as_deref(),
            ),
            SecretChange::Set(key) => provider::models_with_key(
                provider,
                Some(&key),
                cancel,
                self.open_codec(cancel)?.as_deref(),
            ),
        }
    }
    pub fn test(&self, provider: &ProviderConfig, cancel: &CancelToken) -> Result<()> {
        self.models(provider, cancel).map(|_| ())
    }
    pub fn generate(
        &self,
        provider: &ProviderConfig,
        inputs: &ApprovedInputs,
        instruction: &str,
        cancel: &CancelToken,
    ) -> Result<AiPlan> {
        self.validate_credential_binding(provider)?;
        if instruction.trim().is_empty() || instruction.len() > 16 * 1024 {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Provide an instruction of at most 16 KiB",
            ));
        }
        inputs.validate_current()?;
        let prompt = serde_json::to_string(
            &json!({"instruction":instruction,"approved":inputs.prompt_inputs()}),
        )?;
        let codec = self.open_codec(cancel)?;
        let raw = provider::request(
            provider,
            self.secrets.as_ref(),
            plan::SYSTEM_PROMPT,
            &prompt,
            cancel,
            codec.as_deref(),
        )?;
        cancel.check()?;
        parse_plan(&raw, inputs)
    }
}
