//! 本地规则与模型输出共用同一套校验、预览、身份绑定和执行流程。
use super::*;
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Numbering {
    pub prefix: String,
    pub digits: u8,
}

impl Numbering {
    pub fn preview(&self, paths: &[PathBuf], summary: String) -> Result<FilePlan> {
        let parents = paths
            .iter()
            .filter_map(|p| p.parent().map(Path::to_owned))
            .collect::<HashSet<_>>();
        self.build(
            &ApprovedInputs::capture(paths, &parents.into_iter().collect::<Vec<_>>())?,
            summary,
            true,
        )
    }

    pub(super) fn build(
        &self,
        inputs: &ApprovedInputs,
        summary: String,
        local: bool,
    ) -> Result<FilePlan> {
        if !(1..=4).contains(&self.digits)
            || self.prefix.trim().is_empty()
            || self.prefix.len() > 255
        {
            return Err(invalid("Invalid name prefix or number width"));
        }
        let mut operations = Vec::new();
        for (index, input) in inputs.inputs.iter().enumerate() {
            if input.identity.kind != FileKind::File {
                return Err(invalid("Numbering requires regular files"));
            }
            let mut new_name = format!(
                "{}{:0width$}",
                self.prefix,
                index + 1,
                width = self.digits as usize
            );
            if let Some(ext) = input.path.extension() {
                new_name.push('.');
                new_name.push_str(
                    ext.to_str()
                        .ok_or_else(|| invalid("Cannot preserve file extension"))?,
                );
            }
            if input.path.file_name() == Some(new_name.as_ref()) {
                continue;
            }
            operations.push(PlanOperation::Rename {
                id: format!("n{index}"),
                source: format!("input:{index}"),
                new_name,
            });
        }
        let mut plan = build_plan(
            PlanDraft {
                schema_version: 1,
                summary,
                operations,
            },
            inputs,
            if local { Origin::Local } else { Origin::Model },
        )?;
        plan.numbering = Some(self.clone());
        Ok(plan)
    }
}

#[derive(Debug)]
pub struct SortPreview {
    pub plan: FilePlan,
    pub skipped: Vec<PathBuf>,
}

impl SortPreview {
    /// 按界面已选的类型标签分组。只复用当前目录中的真实文件夹，绝不跟随同名链接。
    pub fn by_kind(root: &Path, files: &[(PathBuf, String)], summary: String) -> Result<Self> {
        let mut groups = BTreeMap::<&str, Vec<&PathBuf>>::new();
        let mut unique = HashSet::new();
        for (path, kind) in files {
            leaf(kind)?;
            if !root.is_absolute() || path.parent() != Some(root) || !unique.insert(path) {
                return Err(invalid("Choose distinct files in this folder"));
            }
            groups.entry(kind).or_default().push(path);
        }
        let mut sources = Vec::new();
        let mut targets = vec![root.to_owned()];
        let mut operations = Vec::new();
        let mut skipped = Vec::new();
        for (group, (name, members)) in groups.into_iter().enumerate() {
            let folder = root.join(name);
            let exists = match std::fs::symlink_metadata(&folder) {
                Ok(meta) if meta.is_dir() => true,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
                _ => {
                    skipped.extend(members.into_iter().cloned());
                    continue;
                }
            };
            let mut destination = None;
            for path in members {
                let target = folder.join(
                    path.file_name()
                        .ok_or_else(|| invalid("Invalid file name"))?,
                );
                if exists
                    && !matches!(std::fs::symlink_metadata(target), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
                {
                    skipped.push(path.clone());
                    continue;
                }
                let dest = destination.get_or_insert_with(|| {
                    if exists {
                        targets.push(folder.clone());
                        format!("dir:{}", targets.len() - 1)
                    } else {
                        operations.push(PlanOperation::CreateDirectory {
                            id: format!("d{group}"),
                            parent: "dir:0".into(),
                            name: name.to_owned(),
                        });
                        format!("result:d{group}")
                    }
                });
                let i = sources.len();
                sources.push(path.clone());
                operations.push(PlanOperation::Move {
                    id: format!("m{i}"),
                    source: format!("input:{i}"),
                    destination: dest.clone(),
                });
            }
        }
        if sources.is_empty() {
            return Err(invalid("No available destinations for these files")
                .with_code("organize.no_target"));
        }
        let inputs = ApprovedInputs::capture(&sources, &targets)?;
        if inputs
            .directories
            .iter()
            .skip(1)
            .any(|dir| dir.link_identity.kind != FileKind::Directory)
            || inputs
                .inputs
                .iter()
                .any(|file| file.identity.kind != FileKind::File)
        {
            return Err(invalid("File or folder changed during organization"));
        }
        let plan = build_plan(
            PlanDraft {
                schema_version: 1,
                summary,
                operations,
            },
            &inputs,
            Origin::Local,
        )?;
        Ok(Self { plan, skipped })
    }
}

impl PlanOperation {
    pub(super) fn dependencies(&self, results: &HashMap<String, usize>) -> Vec<usize> {
        let mut indices = Vec::new();
        let mut add = |id: &str| {
            if let Some(&i) = results.get(id) {
                indices.push(i);
            }
        };
        match self {
            Self::Rename { source, .. } | Self::Trash { source, .. } => add(source),
            Self::Move {
                source,
                destination,
                ..
            } => {
                add(source);
                add(destination);
            }
            Self::CreateDirectory { parent, .. } => add(parent),
            Self::Compress {
                sources,
                destination,
                ..
            } => {
                for source in sources {
                    add(source);
                }
                add(destination);
            }
        }
        indices
    }
}

impl FilePlan {
    pub fn numbering(&self) -> Option<&Numbering> {
        self.numbering.as_ref()
    }
    pub fn is_local(&self) -> bool {
        matches!(self.origin, Origin::Local)
    }
    pub fn rows(&self) -> impl ExactSizeIterator<Item = (&FileOperation, bool)> {
        self.steps
            .iter()
            .map(|step| (&step.resolved, step.included))
    }
    pub fn included_operations(&self) -> impl Iterator<Item = &PlanOperation> {
        self.operations
            .iter()
            .zip(&self.steps)
            .filter_map(|(op, s)| s.included.then_some(op))
    }
    pub fn select_all(&mut self, checked: bool) {
        for step in &mut self.steps {
            step.included = checked;
        }
    }
    /// 依赖只指向更早的步骤。勾选时补齐上游，取消时一并排除下游。
    pub fn select_step(&mut self, index: usize, checked: bool) {
        if index >= self.steps.len() {
            return;
        }
        self.steps[index].included = checked;
        if checked {
            for i in (0..=index).rev() {
                let (before, step) = self.steps.split_at_mut(i);
                if step[0].included {
                    for &dep in &step[0].dependencies {
                        before[dep].included = true;
                    }
                }
            }
        } else {
            for i in index + 1..self.steps.len() {
                if self.steps[i]
                    .dependencies
                    .iter()
                    .any(|&dep| !self.steps[dep].included)
                {
                    self.steps[i].included = false;
                }
            }
            // 本地分类不会单独创建空文件夹。
            if self.is_local() {
                let used: HashSet<_> = self
                    .steps
                    .iter()
                    .filter(|s| s.included)
                    .flat_map(|s| s.dependencies.iter().copied())
                    .collect();
                for (i, step) in self.steps.iter_mut().enumerate() {
                    if matches!(step.resolved, FileOperation::CreateDirectory { .. })
                        && !used.contains(&i)
                    {
                        step.included = false;
                    }
                }
            }
        }
    }
    /// 只允许在本次分类计划的已有分组间改派，不接受任意路径。
    pub fn regrouped(&self, index: usize, peer: usize) -> Result<Self> {
        let group = |i| match self.operations.get(i) {
            Some(PlanOperation::Move { destination, .. }) if self.is_local() => {
                Ok(destination.clone())
            }
            _ => Err(invalid("Choose a file in another group")),
        };
        let (from, to) = (group(index)?, group(peer)?);
        if from == to {
            return Err(invalid("Choose another group"));
        }
        let mut operations = self.operations.clone();
        let mut moved = operations.remove(index);
        if let PlanOperation::Move { destination, .. } = &mut moved {
            *destination = to;
        }
        operations.insert(if index < peer { peer } else { peer + 1 }, moved);
        if let Some(id) = from.strip_prefix("result:")
            && !operations.iter().any(
                |op| matches!(op, PlanOperation::Move { destination, .. } if destination == &from),
            )
        {
            operations.retain(|op| op.id() != id);
        }
        let checked: HashSet<_> = self.included_operations().map(PlanOperation::id).collect();
        let mut plan = build_plan(
            PlanDraft {
                schema_version: 1,
                summary: self.summary.clone(),
                operations,
            },
            &self.inputs,
            Origin::Local,
        )?;
        let mut used = HashSet::new();
        for (op, step) in plan.operations.iter().zip(plan.steps.iter_mut()).rev() {
            step.included = match op {
                PlanOperation::Move { destination, .. } if checked.contains(op.id()) => {
                    used.insert(destination.as_str());
                    true
                }
                PlanOperation::CreateDirectory { id, .. } => {
                    used.contains(format!("result:{id}").as_str())
                }
                _ => false,
            };
        }
        Ok(plan)
    }

    /// 修改叶名后重新解析所有依赖；复用原批准对象，不能重新采集已被替换的路径。
    pub fn edited(&self, index: usize, value: String) -> Result<Self> {
        let mut operations = self.operations.clone();
        match operations.get_mut(index) {
            Some(
                PlanOperation::Rename { new_name: name, .. }
                | PlanOperation::CreateDirectory { name, .. }
                | PlanOperation::Compress { name, .. },
            ) => *name = value,
            _ => return Err(invalid("This step has no editable name")),
        }
        let mut plan = build_plan(
            PlanDraft {
                schema_version: 1,
                summary: self.summary.clone(),
                operations,
            },
            &self.inputs,
            self.origin.clone(),
        )?;
        for (new, old) in plan.steps.iter_mut().zip(&self.steps) {
            new.included = old.included;
        }
        Ok(plan)
    }
}
