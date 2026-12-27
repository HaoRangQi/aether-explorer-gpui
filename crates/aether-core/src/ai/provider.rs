use super::{AiCodec, CodecOperation, CodecProvider};
use crate::{
    AppError, AppErrorKind, CancelToken, Result,
    secrets::{SecretId, SecretRead, SecretStore, SecretString},
};
use aether_plugin_protocol::ai_codec::CompletionInput;
use reqwest::{
    blocking::{Client, RequestBuilder},
    header::LOCATION,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    io::Read,
    time::{Duration, Instant},
};
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    #[serde(rename = "claude")]
    Claude,
    #[serde(rename = "openai")]
    OpenAi,
    #[serde(rename = "ollama")]
    Ollama,
}
impl ProviderKind {
    pub const OLLAMA_URL: &'static str = "http://localhost:11434";

    fn codec_provider(self) -> CodecProvider {
        match self {
            Self::Claude => CodecProvider::Claude,
            Self::OpenAi => CodecProvider::Openai,
            Self::Ollama => CodecProvider::Ollama,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProviderConfig {
    pub id: String,
    #[serde(default)]
    pub revision: u64,
    pub name: String,
    #[serde(rename = "type", alias = "kind")]
    pub kind: ProviderKind,
    #[serde(default, alias = "base_url")]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    pub enabled: bool,
    #[serde(default, alias = "secret_id")]
    pub secret_id: Option<SecretId>,
}
impl ProviderConfig {
    pub fn new(name: impl Into<String>, kind: ProviderKind) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            revision: 0,
            name: name.into(),
            kind,
            base_url: String::new(),
            model: match kind {
                ProviderKind::Claude => "claude-sonnet-4-5",
                ProviderKind::OpenAi => "gpt-4.1-mini",
                ProviderKind::Ollama => "llama3.2",
            }
            .into(),
            enabled: true,
            secret_id: None,
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty() || self.name.trim().is_empty() {
            return Err(invalid("Provider name and ID are required"));
        }
        self.endpoint(false)?;
        Ok(())
    }
    pub fn endpoint(&self, models: bool) -> Result<Url> {
        let base = if self.base_url.trim().is_empty() {
            match self.kind {
                ProviderKind::Claude => "https://api.anthropic.com",
                ProviderKind::OpenAi => "https://api.openai.com",
                ProviderKind::Ollama => ProviderKind::OLLAMA_URL,
            }
        } else {
            self.base_url.trim()
        };
        let mut url = Url::parse(base).map_err(|_| invalid("Invalid AI endpoint"))?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(invalid(
                "AI endpoint must be an HTTP(S) origin or API base without credentials, query, or fragment",
            ));
        }
        let suffix = match (self.kind, models) {
            (ProviderKind::Claude, true) | (ProviderKind::OpenAi, true) => "v1/models",
            (ProviderKind::Claude, false) => "v1/messages",
            (ProviderKind::OpenAi, false) => "v1/chat/completions",
            (ProviderKind::Ollama, true) => "api/tags",
            (ProviderKind::Ollama, false) => "api/chat",
        };
        let prefix = url.path().trim_end_matches('/');
        let suffix = if prefix.ends_with("/v1") {
            suffix.strip_prefix("v1/").unwrap_or(suffix)
        } else if prefix.ends_with("/api") {
            suffix.strip_prefix("api/").unwrap_or(suffix)
        } else {
            suffix
        };
        url.set_path(&format!("{prefix}/{suffix}"));
        Ok(url)
    }
}
fn invalid(detail: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}
fn network(detail: &str) -> AppError {
    AppError::new(AppErrorKind::Network, detail)
}

fn credential(
    provider: &ProviderConfig,
    secrets: &dyn SecretStore,
) -> Result<Option<SecretString>> {
    let Some(id) = &provider.secret_id else {
        return if provider.kind == ProviderKind::Ollama {
            Ok(None)
        } else {
            Err(AppError::new(
                AppErrorKind::Authentication,
                "Enter this provider's API key",
            ))
        };
    };
    match secrets.get(id)? {
        SecretRead::Available(value) => Ok(Some(value)),
        SecretRead::Missing => Err(AppError::new(
            AppErrorKind::Authentication,
            "Provider credential is missing",
        )),
        SecretRead::LockedOrDenied => Err(AppError::new(
            AppErrorKind::PermissionDenied,
            "Keychain is locked or access was denied",
        )),
    }
}
fn authorize(
    request: RequestBuilder,
    kind: ProviderKind,
    secret: Option<&SecretString>,
) -> Result<RequestBuilder> {
    let Some(secret) = secret else {
        return Ok(request);
    };
    let key = secret.expose_secret();
    if key.contains(['\r', '\n', '\0']) {
        return Err(invalid("API key contains control characters"));
    }
    Ok(match kind {
        ProviderKind::Claude => request
            .header("x-api-key", key)
            .header("anthropic-version", "2023-06-01"),
        _ => request.bearer_auth(key),
    })
}

fn send(
    provider: &ProviderConfig,
    secrets: &dyn SecretStore,
    models: bool,
    body: Option<&Value>,
    cancel: &CancelToken,
) -> Result<Value> {
    let secret = credential(provider, secrets)?;
    send_with_key(provider, secret.as_ref(), models, body, cancel)
}

fn send_with_key(
    provider: &ProviderConfig,
    secret: Option<&SecretString>,
    models: bool,
    body: Option<&Value>,
    cancel: &CancelToken,
) -> Result<Value> {
    provider.validate()?;
    if !provider.enabled {
        return Err(AppError::new(
            AppErrorKind::Unsupported,
            "Provider is disabled",
        ));
    }
    cancel.check()?;
    if secret.is_none() && provider.kind != ProviderKind::Ollama {
        return Err(AppError::new(
            AppErrorKind::Authentication,
            "Enter this provider's API key",
        )
        .with_code("ai.key_required"));
    }
    let mut url = provider.endpoint(models)?;
    let origin = url.origin();
    let started = Instant::now();
    let timeout = Duration::from_secs(30);
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| network("Could not initialize AI client"))?;
    for redirects in 0..=5 {
        cancel.check()?;
        let remaining = timeout
            .checked_sub(started.elapsed())
            .filter(|d| !d.is_zero())
            .ok_or_else(|| network("AI request timed out"))?;
        let request = if let Some(body) = body {
            client.post(url.clone()).json(body)
        } else {
            client.get(url.clone())
        };
        let mut response = authorize(request.timeout(remaining), provider.kind, secret)?
            .send()
            .map_err(|_| network("AI request failed or timed out"))?;
        cancel.check()?;
        if response.status().is_redirection() {
            if redirects == 5 {
                return Err(network("Too many AI endpoint redirects"));
            }
            let location = response
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| network("AI redirect has no valid Location"))?;
            let next = url
                .join(location)
                .map_err(|_| network("Invalid AI redirect URL"))?;
            if next.origin() != origin || !next.username().is_empty() || next.password().is_some() {
                return Err(network("AI redirect to another origin was refused"));
            }
            url = next;
            continue;
        }
        if matches!(response.status().as_u16(), 401 | 403) {
            return Err(AppError::new(
                AppErrorKind::Authentication,
                "AI provider rejected authentication",
            ));
        }
        if !response.status().is_success() {
            return Err(network(&format!(
                "AI provider returned HTTP {}",
                response.status().as_u16()
            )));
        }
        let mut bytes = Vec::new();
        let mut buffer = [0; 8192];
        loop {
            cancel.check()?;
            let n = response
                .read(&mut buffer)
                .map_err(|_| network("AI response read failed"))?;
            if n == 0 {
                break;
            }
            if bytes.len() + n > 4 * 1024 * 1024 {
                return Err(AppError::new(
                    AppErrorKind::ResourceLimit,
                    "AI response exceeds 4 MiB",
                ));
            }
            bytes.extend_from_slice(&buffer[..n]);
        }
        return serde_json::from_slice(&bytes)
            .map_err(|_| invalid("AI provider returned invalid JSON"));
    }
    Err(network("AI provider returned no response"))
}

pub(super) fn models(
    provider: &ProviderConfig,
    secrets: &dyn SecretStore,
    cancel: &CancelToken,
    codec: Option<&dyn AiCodec>,
) -> Result<Vec<String>> {
    let value = send(provider, secrets, true, None, cancel)?;
    decode_models(provider.kind, value, cancel, codec)
}

pub(super) fn models_with_key(
    provider: &ProviderConfig,
    key: Option<&SecretString>,
    cancel: &CancelToken,
    codec: Option<&dyn AiCodec>,
) -> Result<Vec<String>> {
    let value = send_with_key(provider, key, true, None, cancel)?;
    decode_models(provider.kind, value, cancel, codec)
}

fn decode_models(
    kind: ProviderKind,
    value: Value,
    cancel: &CancelToken,
    codec: Option<&dyn AiCodec>,
) -> Result<Vec<String>> {
    let Some(codec) = codec else {
        return parse_models(kind, value);
    };
    let bytes = codec.transform(
        kind.codec_provider(),
        CodecOperation::Models,
        &serde_json::to_vec(&value)?,
        cancel,
    )?;
    let mut models: Vec<String> = serde_json::from_slice(&bytes)
        .map_err(|_| invalid("AI codec returned an invalid model list"))?;
    if models.len() > 10_000 {
        return Err(AppError::new(
            AppErrorKind::ResourceLimit,
            "AI codec returned too many models",
        ));
    }
    models.sort();
    models.dedup();
    Ok(models)
}

fn parse_models(kind: ProviderKind, value: Value) -> Result<Vec<String>> {
    let items = value
        .get(if kind == ProviderKind::Ollama {
            "models"
        } else {
            "data"
        })
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("Provider model list has an unexpected schema"))?;
    if items.len() > 10_000 {
        return Err(AppError::new(
            AppErrorKind::ResourceLimit,
            "Provider returned too many models",
        ));
    }
    let field = if kind == ProviderKind::Ollama {
        "name"
    } else {
        "id"
    };
    let mut result = items
        .iter()
        .map(|item| {
            item.get(field)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| invalid("Provider returned a model without an ID"))
        })
        .collect::<Result<Vec<_>>>()?;
    result.sort();
    result.dedup();
    Ok(result)
}
pub(super) fn request(
    provider: &ProviderConfig,
    secrets: &dyn SecretStore,
    system: &str,
    user: &str,
    cancel: &CancelToken,
    codec: Option<&dyn AiCodec>,
) -> Result<String> {
    if provider.model.trim().is_empty() {
        return Err(invalid("Select a model"));
    }
    let body = if let Some(codec) = codec {
        let input = CompletionInput {
            model: provider.model.clone(),
            system: system.into(),
            user: user.into(),
        };
        let bytes = codec.transform(
            provider.kind.codec_provider(),
            CodecOperation::Request,
            &serde_json::to_vec(&input)?,
            cancel,
        )?;
        let body: Value = serde_json::from_slice(&bytes)
            .map_err(|_| invalid("AI codec returned invalid request JSON"))?;
        if !body.is_object() {
            return Err(invalid("AI codec request must be a JSON object"));
        }
        body
    } else {
        match provider.kind {
            ProviderKind::Claude => {
                json!({"model":provider.model,"max_tokens":8192,"system":system,"messages":[{"role":"user","content":user}]})
            }
            ProviderKind::OpenAi => {
                json!({"model":provider.model,"messages":[{"role":"system","content":system},{"role":"user","content":user}],"temperature":0.2})
            }
            ProviderKind::Ollama => {
                json!({"model":provider.model,"stream":false,"format":"json","messages":[{"role":"system","content":system},{"role":"user","content":user}]})
            }
        }
    };
    let value = send(provider, secrets, false, Some(&body), cancel)?;
    if let Some(codec) = codec {
        let bytes = codec.transform(
            provider.kind.codec_provider(),
            CodecOperation::Response,
            &serde_json::to_vec(&value)?,
            cancel,
        )?;
        return String::from_utf8(bytes).map_err(|_| invalid("AI codec returned invalid UTF-8"));
    }
    match provider.kind {
        ProviderKind::Claude => {
            let blocks = value
                .get("content")
                .and_then(Value::as_array)
                .ok_or_else(|| invalid("Claude response has no content"))?;
            let text = blocks
                .iter()
                .filter(|b| b.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|b| b.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("");
            if text.is_empty() {
                Err(invalid("Claude response has no text"))
            } else {
                Ok(text)
            }
        }
        ProviderKind::OpenAi => value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| invalid("OpenAI response has no message content")),
        ProviderKind::Ollama => value
            .pointer("/message/content")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| invalid("Ollama response has no message content")),
    }
}
