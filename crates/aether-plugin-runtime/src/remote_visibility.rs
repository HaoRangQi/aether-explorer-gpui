use crate::{behavior::Plan, installation::PluginService};
use aether_core::{
    AppError, AppErrorKind, CancelToken, Result,
    remote::{RemoteVisibility, default_visible},
};
use aether_plugin_protocol::{
    behavior::{MAX_REMOTE_NAME_BYTES, MAX_REMOTE_NAMES, Target},
    ipc::{HostRequest, PluginEvent},
};
use std::time::{Duration, Instant};

impl RemoteVisibility for PluginService {
    fn filter(
        &self,
        names: &[&str],
        deadline: Instant,
        cancel: &CancelToken,
    ) -> Result<Option<Vec<bool>>> {
        cancel.check()?;
        let Some(plan) = Plan::resolve(&self.store.load_code_plugins()?, Target::RemoteVisibility)
        else {
            return Ok(None);
        };
        let chain = self.open_behavior_until(&plan, deadline, || cancel.is_cancelled())?;
        let stopped = || cancel.is_cancelled() || chain.revoked();
        let mut result = Vec::with_capacity(names.len());
        let mut rest = names;
        while !rest.is_empty() {
            let count = batch_size(rest)?;
            let (batch, next) = rest.split_at(count);
            let until = deadline.min(Instant::now() + Duration::from_millis(250));
            let mask = chain.evaluate(
                vec![true; count],
                |mut mask| {
                    for (keep, name) in mask.iter_mut().zip(batch) {
                        *keep &= default_visible(name);
                    }
                    mask
                },
                |mask| mask.len() == count,
                |session, input, output| {
                    session.request(
                        |request_id| HostRequest::InvokeRemoteVisibility {
                            request_id,
                            names: batch.iter().map(|name| (*name).to_owned()).collect(),
                            input: input.clone(),
                            output: output.cloned(),
                        },
                        |id, event| match event {
                            PluginEvent::RemoteVisibility {
                                request_id,
                                forward,
                                visible,
                            } if request_id == id
                                && visible.len() == count
                                && (!forward || output.is_none()) =>
                            {
                                Some((forward, visible))
                            }
                            _ => None,
                        },
                        until,
                        stopped,
                    )
                },
            )?;
            if stopped() || Instant::now() >= until {
                return Err(AppError::internal("Remote visibility expired or revoked"));
            }
            result.extend(mask);
            rest = next;
        }
        Ok(Some(result))
    }
}

fn batch_size(names: &[&str]) -> Result<usize> {
    let mut bytes = 0;
    for (index, name) in names.iter().take(MAX_REMOTE_NAMES).enumerate() {
        bytes += name.len();
        if bytes > MAX_REMOTE_NAME_BYTES {
            return if index == 0 {
                Err(AppError::new(
                    AppErrorKind::ResourceLimit,
                    "Remote filename exceeds component budget",
                ))
            } else {
                Ok(index)
            };
        }
    }
    Ok(names.len().min(MAX_REMOTE_NAMES))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_never_splits_a_name_and_limits_both_count_and_bytes() {
        let name = "甲".repeat(MAX_REMOTE_NAME_BYTES / 3);
        assert_eq!(batch_size(&[&name, "a"]).unwrap(), 1);
        assert!(batch_size(&[&format!("{name}x")]).is_err());
        assert_eq!(
            batch_size(&vec!["a"; MAX_REMOTE_NAMES + 1]).unwrap(),
            MAX_REMOTE_NAMES
        );
    }
}
