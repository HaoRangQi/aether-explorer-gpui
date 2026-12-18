//! 每次只委托给下一层一次。插件无法重入宿主或指定另一个目标。
use crate::{installation::PluginService, session::Session};
use aether_core::{AppError, Result, plugins::CodePluginRegistry};
use aether_plugin_protocol::{
    behavior::{Hook, Mode, Target, Value},
    ipc::{HostRequest, PluginEvent},
};
use std::{
    cmp::Reverse,
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    target: Target,
    layers: Vec<(String, Hook)>,
}

impl Plan {
    pub fn resolve(registry: &CodePluginRegistry, target: Target) -> Option<Self> {
        let mut layers: Vec<_> = registry
            .installed
            .iter()
            .filter(|p| p.enabled)
            .filter_map(|p| {
                let hook = *p
                    .manifest
                    .contributes
                    .behaviors
                    .iter()
                    .find(|h| h.target == target)?;
                Some((p, hook))
            })
            .collect();
        if layers.is_empty() {
            return None;
        }
        layers.sort_by_key(|(p, h)| (h.mode == Mode::Replace, Reverse(h.priority), &p.manifest.id));
        Some(Self {
            target,
            layers: layers
                .into_iter()
                .map(|(p, h)| (p.package_hash.clone(), h))
                .collect(),
        })
    }
}

pub struct Chain {
    target: Target,
    layers: Vec<(Arc<Session>, Mode)>,
}

impl PluginService {
    pub fn open_behavior(&self, plan: &Plan, cancelled: impl Fn() -> bool) -> Result<Chain> {
        self.open_behavior_until(plan, Instant::now() + Duration::from_secs(30), cancelled)
    }

    pub(crate) fn open_behavior_until(
        &self,
        plan: &Plan,
        deadline: Instant,
        cancelled: impl Fn() -> bool,
    ) -> Result<Chain> {
        if Plan::resolve(&self.store.load_code_plugins()?, plan.target).as_ref() != Some(plan) {
            return Err(AppError::internal("Behavior registration changed"));
        }
        let mut layers = Vec::new();
        for (hash, hook) in &plan.layers {
            let session =
                self.open_session(hash, plan.target.api_version(), deadline, &cancelled)?;
            layers.push((session, hook.mode));
        }
        Ok(Chain {
            target: plan.target,
            layers,
        })
    }
}

impl Chain {
    pub fn invoke(
        &mut self,
        dark: bool,
        input: Value,
        default: impl FnOnce(Value) -> Value,
        cancelled: impl Fn() -> bool,
    ) -> Result<Value> {
        let deadline = Instant::now() + Duration::from_millis(250);
        let stopped = || cancelled() || self.revoked();
        let valid = |v: Value| v.valid() && v.target() == self.target;
        if !valid(input) || stopped() {
            return Err(AppError::internal("Invalid or revoked behavior"));
        }
        let call = |session: &Session, input: &Value, output: Option<&Value>| {
            session.request(
                |request_id| HostRequest::InvokeBehavior {
                    request_id,
                    dark,
                    input: *input,
                    output: output.copied(),
                },
                |id, event| match event {
                    PluginEvent::Behavior {
                        request_id,
                        forward,
                        value,
                    } if id == request_id && valid(value) && (!forward || output.is_none()) => {
                        Some((forward, value))
                    }
                    _ => None,
                },
                deadline,
                stopped,
            )
        };
        let result = self.evaluate(input, default, |v| valid(*v), call)?;
        if stopped() || Instant::now() >= deadline {
            return Err(AppError::internal("Behavior expired or revoked"));
        }
        Ok(result)
    }

    pub(crate) fn revoked(&self) -> bool {
        self.layers.iter().any(|(session, _)| session.revoked())
    }

    /// 两类 WIT 只负责各自的值域和编解码，委托次数与逆序返回由同一处控制。
    pub(crate) fn evaluate<T>(
        &self,
        input: T,
        default: impl FnOnce(T) -> T,
        valid: impl Fn(&T) -> bool,
        call: impl Fn(&Session, &T, Option<&T>) -> Result<(bool, T)>,
    ) -> Result<T> {
        let mut stack = Vec::with_capacity(self.layers.len());
        let mut current = input;
        let mut result = None;
        for (session, mode) in &self.layers {
            let (forward, value) = call(session, &current, None)?;
            match (mode, forward) {
                (Mode::Around, false) | (Mode::Replace, true) => {
                    return Err(AppError::internal("Behavior violated its declared mode"));
                }
                (_, false) => {
                    result = Some(value);
                    break;
                }
                (_, true) => {
                    stack.push((session, current));
                    current = value;
                }
            }
        }
        let mut result = result.unwrap_or_else(|| default(current));
        if !valid(&result) {
            return Err(AppError::internal("Invalid default behavior result"));
        }
        for (session, original) in stack.into_iter().rev() {
            result = call(session, &original, Some(&result))?.1;
        }
        Ok(result)
    }
}
