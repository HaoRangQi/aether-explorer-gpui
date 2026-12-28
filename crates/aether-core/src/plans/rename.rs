use super::*;

/// 仅在本次任务和打开它的窗口间传递，不能从持久化的表格或历史恢复执行权限。
#[derive(Clone, Debug)]
pub struct RenameReview {
    pub plan: FilePlan,
    pub requested: aether_plugin_protocol::ContributionRef,
    pub registry_revision: u64,
    pub workbench_revision: u64,
}

/// 只在宿主保留路径和身份。必须在调用组件前绑定，不能用返回时的新文件替代原选区。
pub struct RenameInputs(ApprovedInputs);

impl RenameInputs {
    pub fn capture(sources: &[(PathBuf, ObjectIdentity)]) -> Result<Self> {
        if sources.is_empty() || sources.len() > aether_plugin_protocol::MAX_RENAME_FILES {
            return Err(invalid("Select between 1 and 500 files for rename"));
        }
        let paths: Vec<_> = sources.iter().map(|(path, _)| path.clone()).collect();
        let parents: HashSet<_> = paths
            .iter()
            .filter_map(|p| p.parent().map(PathBuf::from))
            .collect();
        let inputs = ApprovedInputs::capture(&paths, &parents.into_iter().collect::<Vec<_>>())?;
        if inputs.inputs.len() != sources.len()
            || inputs
                .inputs
                .iter()
                .zip(sources)
                .any(|(input, (_, expected))| {
                    input.identity.kind != FileKind::File || input.identity != *expected
                })
        {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Rename requires distinct unchanged local regular files",
            ));
        }
        Ok(Self(inputs))
    }

    pub fn propose(
        &self,
        changes: Vec<(usize, String)>,
        provider: PluginProvenance,
    ) -> Result<FilePlan> {
        if changes.is_empty() || changes.len() > self.0.inputs.len() {
            return Err(invalid(
                "Expected one or more rename candidates within the selection",
            ));
        }
        let operations = changes
            .into_iter()
            .map(|(index, new_name)| PlanOperation::Rename {
                id: format!("rename-{index}"),
                source: format!("input:{index}"),
                new_name,
            })
            .collect();
        build_plan(
            PlanDraft {
                schema_version: 1,
                summary: format!("{} · {}", provider.plugin_id, provider.contribution_id),
                operations,
            },
            &self.0,
            Origin::Plugin(Box::new(provider)),
        )
    }
}

/// 生成、编辑和整批开始前检查；实际写入仍走逐项禁止覆盖的原子操作。
pub(super) fn validate(operation: &FileOperation) -> Result<()> {
    let FileOperation::Rename { source, new_name } = operation else {
        return Err(invalid("Expected a rename proposal"));
    };
    let name = new_name.to_string_lossy();
    if name.len() > 255
        || name.trim().is_empty()
        || source.file_name() == Some(new_name.as_os_str())
        || name
            .chars()
            .any(|ch| matches!(ch,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
    {
        return Err(invalid("Expected a different name of at most 255 bytes"));
    }
    let target = source.with_file_name(new_name);
    match std::fs::symlink_metadata(&target) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(AppError::from_io(&e, &target)),
        Ok(_) => Err(
            AppError::new(AppErrorKind::Conflict, "Rename destination already exists")
                .with_code("operation.destination_exists")
                .at(target),
        ),
    }
}
