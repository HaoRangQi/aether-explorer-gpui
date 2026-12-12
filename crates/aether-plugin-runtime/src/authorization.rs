use aether_core::{
    AppError, AppErrorKind, CancelToken, Result,
    plugins::{CodePluginRegistry, ContributionBinding},
};
use aether_plugin_protocol::ContributionRef;

#[derive(Clone)]
pub(crate) struct ExecutionAuthorization {
    pub requested: ContributionRef,
    pub requested_hash: String,
    pub effective: ContributionBinding,
}

impl ExecutionAuthorization {
    pub fn capture(registry: &CodePluginRegistry, requested: ContributionRef) -> Result<Self> {
        let effective = registry.effective_contribution(&requested)?;
        let requested_hash = registry
            .installed
            .iter()
            .find(|package| package.manifest.id == requested.plugin_id)
            .ok_or_else(|| {
                AppError::new(
                    AppErrorKind::Conflict,
                    "The requested plugin package disappeared while resolving its contribution",
                )
                .with_code("plugins.requested_package_missing")
            })?
            .package_hash
            .clone();
        Ok(Self {
            requested,
            requested_hash,
            effective: ContributionBinding {
                contribution: effective.contribution,
                package_hash: effective.package_hash.into(),
            },
        })
    }

    pub fn valid(&self, registry: &CodePluginRegistry) -> bool {
        if self.requested.kind == aether_plugin_protocol::ContributionKind::ArchiveEncoder {
            return registry.resolve_zip_provider().is_ok_and(|actual| {
                actual.contribution == self.effective.contribution
                    && actual.package_hash == self.effective.package_hash
            });
        }
        registry.installed.iter().any(|package| {
            package.manifest.id == self.requested.plugin_id
                && package.package_hash == self.requested_hash
        }) && registry
            .effective_contribution(&self.requested)
            .is_ok_and(|actual| {
                actual.contribution == self.effective.contribution
                    && actual.package_hash == self.effective.package_hash
            })
    }
}

pub(crate) struct RunningTask {
    pub authorization: ExecutionAuthorization,
    pub cancel: CancelToken,
}
