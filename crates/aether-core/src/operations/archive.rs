//! Core 持有文件事务；编码器只获得当前输入条目和唯一暂存输出。
use super::{ConfirmedPlan, execute, staging::PrivateStage};
use crate::{
    AppError, AppErrorKind, FileKind, OperationContext, OperationResult, OutputIdentity, Result,
    Store,
    fs::anchored::{AnchoredDir, Source, changed},
    platform::{AtomicFs, TrashService},
};
use aether_plugin_protocol::ipc::{ArchiveEntry, ArchiveEntryKind, FileReadResult};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    ffi::OsString,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
};

pub trait ArchiveIo {
    fn output_token(&self) -> &str;
    fn next_entry(&mut self) -> Result<Option<ArchiveEntry>>;
    fn read_entry(
        &mut self,
        token: &str,
        expected_offset: u64,
        max_bytes: u32,
    ) -> Result<FileReadResult>;
    fn finish_entry(&mut self, token: &str) -> Result<()>;
    fn append_output(
        &mut self,
        output_token: &str,
        expected_offset: u64,
        bytes: &[u8],
    ) -> Result<u64>;
}

pub trait ArchiveEncoder: Send + Sync {
    /// 成功后本次执行独占生命周期；失败不得释放其他执行的资源。
    fn begin_execution(&self, _context: &OperationContext) -> Result<()> {
        Ok(())
    }
    fn encode(&self, io: &mut dyn ArchiveIo, context: &OperationContext) -> Result<()>;
    fn check_authorization(&self) -> Result<()>;
    /// 实现方在与授权变更串行化的临界段内调用一次 commit，不在其内部再取 Store 锁。
    fn commit_authorized(&self, commit: &mut dyn FnMut() -> Result<()>) -> Result<()>;
    fn provenance(&self) -> Option<crate::history::PluginProvenance> {
        None
    }
    fn finish_execution(&self) {}
}

#[derive(Clone, Copy, Debug)]
pub struct ArchiveExecutionBudget {
    pub entries: usize,
    pub depth: usize,
    pub name_bytes: usize,
    pub file_bytes: u64,
    pub input_bytes: u64,
    pub output_bytes: u64,
}
impl Default for ArchiveExecutionBudget {
    fn default() -> Self {
        Self {
            entries: 100_000,
            depth: 128,
            name_bytes: 4096,
            file_bytes: 8 << 30,
            input_bytes: 20 << 30,
            output_bytes: 24 << 30,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ArchiveExecution<'a> {
    pub encoder: &'a dyn ArchiveEncoder,
    pub budget: ArchiveExecutionBudget,
}
impl ArchiveExecution<'_> {
    pub(super) fn stage<A: AtomicFs>(
        self,
        atomic: &A,
        stage: &PrivateStage<'_, A>,
        sources: Vec<Source>,
        destination: &Path,
        context: &OperationContext,
        outputs: &mut Vec<OutputIdentity>,
    ) -> Result<()> {
        let name = std::ffi::OsStr::new("item");
        let path = stage.path.join(name);
        let mut file = atomic.create_new_file(&stage.dir, name)?;
        let result = encode(
            &mut file,
            sources,
            &[destination.to_owned(), stage.path.clone()],
            context,
            self,
        );
        outputs.push(OutputIdentity {
            path: path.clone(),
            identity: crate::fs::anchored::identity(&file)?,
        });
        let evidence = result?;
        let verified = Source::at(
            AnchoredDir(atomic.clone_dir_file(&stage.dir)?),
            name,
            &path,
            Some(&outputs.last().expect("staged archive").identity),
        )?;
        crate::archive::validate_encoded_output(
            verified.file.as_ref().expect("opened archive"),
            evidence,
            self.budget,
            self.encoder,
            context,
        )?;
        verified.check()?;
        file.sync_all()
            .map_err(|error| AppError::from_io(&error, &path))
    }
}
pub(super) struct ExecutionGuard<'a>(pub &'a dyn ArchiveEncoder);
impl<'a> ExecutionGuard<'a> {
    pub(super) fn begin(
        encoder: &'a dyn ArchiveEncoder,
        context: &OperationContext,
    ) -> Result<Self> {
        encoder.begin_execution(context)?;
        Ok(Self(encoder))
    }
}
impl Drop for ExecutionGuard<'_> {
    fn drop(&mut self) {
        self.0.finish_execution();
    }
}

pub fn execute_operation_with_archive<A: AtomicFs>(
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    encoder: &dyn ArchiveEncoder,
) -> OperationResult {
    execute_operation_with_archive_budget(
        confirmed,
        atomic,
        trash,
        context,
        encoder,
        Default::default(),
    )
}
pub fn execute_operation_with_archive_budget<A: AtomicFs>(
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    encoder: &dyn ArchiveEncoder,
    budget: ArchiveExecutionBudget,
) -> OperationResult {
    execute::execute_inner(
        confirmed,
        atomic,
        trash,
        context,
        None,
        Some(ArchiveExecution { encoder, budget }),
    )
}
#[allow(clippy::too_many_arguments)]
pub fn execute_recorded_operation_with_archive<A: AtomicFs>(
    store: &Store,
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    source: &str,
    title: &str,
    encoder: &dyn ArchiveEncoder,
) -> Result<OperationResult> {
    execute_recorded_operation_with_archive_budget(
        store,
        confirmed,
        atomic,
        trash,
        context,
        source,
        title,
        encoder,
        Default::default(),
    )
}
#[allow(clippy::too_many_arguments)]
pub fn execute_recorded_operation_with_archive_budget<A: AtomicFs>(
    store: &Store,
    confirmed: &ConfirmedPlan,
    atomic: &A,
    trash: &dyn TrashService,
    context: &OperationContext,
    source: &str,
    title: &str,
    encoder: &dyn ArchiveEncoder,
    budget: ArchiveExecutionBudget,
) -> Result<OperationResult> {
    execute::execute_recorded_inner(
        store,
        confirmed,
        atomic,
        trash,
        context,
        source,
        title,
        Some(ArchiveExecution { encoder, budget }),
        None,
    )
}

pub(crate) fn provider_required() -> AppError {
    AppError::new(
        AppErrorKind::Unsupported,
        "ZIP compression requires an explicitly selected archive provider",
    )
    .with_code("archive.provider_required")
}
pub(crate) fn invalid(detail: impl Into<String>) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail).with_code("archive.invalid")
}
fn limit() -> AppError {
    AppError::new(
        AppErrorKind::ResourceLimit,
        "Archive exceeds the approved execution budget",
    )
    .with_code("archive.limit")
}
fn utf8(value: &std::ffi::OsStr) -> Result<&str> {
    value.to_str().ok_or_else(|| {
        AppError::new(
            AppErrorKind::Unsupported,
            "ZIP names and link targets must be valid UTF-8",
        )
    })
}
fn resolved(path: &Path) -> Result<PathBuf> {
    let parent = path.parent().ok_or_else(|| changed(path))?;
    Ok(parent
        .canonicalize()
        .map_err(|e| AppError::from_io(&e, parent))?
        .join(path.file_name().ok_or_else(|| changed(path))?))
}

pub(crate) struct Evidence {
    pub kind: ArchiveEntryKind,
    pub size: u64,
    pub digest: [u8; 32],
}
struct Pending {
    source: Source,
    actual: PathBuf,
    name: String,
    depth: usize,
}
struct Frame {
    pending: Pending,
    children: VecDeque<OsString>,
}
struct Current {
    pending: Pending,
    entry: ArchiveEntry,
    offset: u64,
    eof: bool,
    digest: Sha256,
}
struct Broker<'a> {
    roots: VecDeque<Pending>,
    stack: Vec<Frame>,
    current: Option<Current>,
    evidence: HashMap<String, Evidence>,
    names: HashSet<String>,
    excluded: Vec<PathBuf>,
    output: &'a mut File,
    output_token: String,
    output_offset: u64,
    input_bytes: u64,
    ended: bool,
    failure: Option<AppError>,
    context: &'a OperationContext,
    execution: ArchiveExecution<'a>,
}
impl Broker<'_> {
    fn check(&self) -> Result<()> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        self.context.cancel.check()?;
        self.execution.encoder.check_authorization()
    }
    fn record<T>(&mut self, result: Result<T>) -> Result<T> {
        if let Err(error) = &result {
            self.failure.get_or_insert_with(|| error.clone());
        }
        result
    }
    fn next_pending(&mut self) -> Result<Option<Pending>> {
        while let Some(frame) = self.stack.last_mut() {
            frame.pending.source.check()?;
            if let Some(child) = frame.children.pop_front() {
                let actual = frame.pending.actual.join(&child);
                if self.excluded.contains(&actual) {
                    continue;
                }
                let name = format!("{}/{}", frame.pending.name, utf8(&child)?);
                let path = frame.pending.source.path.join(&child);
                return Ok(Some(Pending {
                    source: Source::at(frame.pending.source.directory()?, &child, &path, None)?,
                    actual,
                    name,
                    depth: frame.pending.depth + 1,
                }));
            }
            self.stack.pop();
        }
        Ok(self.roots.pop_front())
    }
    fn next(&mut self) -> Result<Option<ArchiveEntry>> {
        self.check()?;
        if self.current.is_some() {
            return Err(invalid("Finish the current archive entry before advancing"));
        }
        if self.ended {
            return Ok(None);
        }
        let Some(pending) = self.next_pending()? else {
            self.ended = true;
            return Ok(None);
        };
        pending.source.check()?;
        let budget = self.execution.budget;
        if pending.depth > budget.depth
            || pending.name.len() > budget.name_bytes
            || self.names.len() >= budget.entries
        {
            return Err(limit());
        }
        #[cfg(windows)]
        let name_key = pending.name.to_lowercase();
        #[cfg(not(windows))]
        let name_key = pending.name.clone();
        if !self.names.insert(name_key) {
            return Err(invalid("Selected inputs have duplicate archive names"));
        }
        let kind = match pending.source.identity.kind {
            FileKind::File => ArchiveEntryKind::File,
            FileKind::Directory => ArchiveEntryKind::Directory,
            FileKind::Symlink => ArchiveEntryKind::Symlink,
            _ => {
                return Err(AppError::new(
                    AppErrorKind::Unsupported,
                    "Archive input has an unsupported file type",
                ));
            }
        };
        let link_target = pending
            .source
            .link
            .as_ref()
            .map(|target| utf8(target.as_os_str()).map(str::to_owned))
            .transpose()?;
        let size = match kind {
            ArchiveEntryKind::File => pending.source.identity.size_bytes,
            ArchiveEntryKind::Directory => 0,
            ArchiveEntryKind::Symlink => link_target.as_ref().expect("symlink target").len() as u64,
        };
        self.input_bytes = self.input_bytes.checked_add(size).ok_or_else(limit)?;
        if size > budget.file_bytes || self.input_bytes > budget.input_bytes {
            return Err(limit());
        }
        let entry = ArchiveEntry {
            token: uuid::Uuid::new_v4().to_string(),
            name: pending.name.clone(),
            kind,
            size,
            mode: pending.source.mode,
            link_target,
        };
        entry.validate().map_err(|e| invalid(e.to_string()))?;
        self.current = Some(Current {
            pending,
            entry: entry.clone(),
            offset: 0,
            eof: false,
            digest: Sha256::new(),
        });
        Ok(Some(entry))
    }
    fn read(&mut self, token: &str, offset: u64, max_bytes: u32) -> Result<FileReadResult> {
        self.check()?;
        if max_bytes == 0 || max_bytes > 65_536 {
            return Err(invalid(
                "Archive read chunk must contain 1 through 65536 bytes",
            ));
        }
        let current = self
            .current
            .as_mut()
            .ok_or_else(|| invalid("No current archive entry"))?;
        if current.entry.token != token
            || current.offset != offset
            || current.entry.kind != ArchiveEntryKind::File
            || current.eof
        {
            return Err(invalid("Invalid archive read token, offset or entry state"));
        }
        current.pending.source.check()?;
        let mut bytes = vec![0; max_bytes as usize];
        let count = current
            .pending
            .source
            .file
            .as_mut()
            .expect("opened file")
            .read(&mut bytes)
            .map_err(|e| AppError::from_io(&e, &current.pending.source.path))?;
        bytes.truncate(count);
        current.offset = current.offset.checked_add(count as u64).ok_or_else(limit)?;
        if current.offset > current.entry.size {
            return Err(changed(&current.pending.source.path));
        }
        current.eof = count == 0 || current.offset == current.entry.size;
        current.digest.update(&bytes);
        current.pending.source.check()?;
        Ok(FileReadResult {
            bytes,
            end_of_file: current.eof,
        })
    }
    fn finish(&mut self, token: &str) -> Result<()> {
        self.check()?;
        let current = self
            .current
            .as_ref()
            .ok_or_else(|| invalid("No current archive entry to finish"))?;
        if current.entry.token != token
            || current.entry.kind == ArchiveEntryKind::File
                && (!current.eof || current.offset != current.entry.size)
        {
            return Err(invalid(
                "Invalid archive finish token or unread file contents",
            ));
        }
        current.pending.source.check()?;
        let mut current = self.current.take().expect("checked current");
        if let Some(target) = &current.entry.link_target {
            current.digest.update(target.as_bytes());
        }
        self.evidence.insert(
            current.entry.name,
            Evidence {
                kind: current.entry.kind,
                size: current.entry.size,
                digest: current.digest.finalize().into(),
            },
        );
        if current.entry.kind == ArchiveEntryKind::Directory {
            let mut children = current.pending.source.directory()?.entries()?;
            children.retain(|name| !self.excluded.contains(&current.pending.actual.join(name)));
            children.sort();
            if children.len()
                > self
                    .execution
                    .budget
                    .entries
                    .saturating_sub(self.names.len())
            {
                return Err(limit());
            }
            current.pending.source.check()?;
            self.stack.push(Frame {
                pending: current.pending,
                children: children.into(),
            });
        }
        Ok(())
    }
    fn append(&mut self, token: &str, offset: u64, bytes: &[u8]) -> Result<u64> {
        self.check()?;
        if token != self.output_token
            || offset != self.output_offset
            || bytes.is_empty()
            || bytes.len() > 65_536
        {
            return Err(invalid(
                "Invalid archive output token, offset or chunk length",
            ));
        }
        let next = self
            .output_offset
            .checked_add(bytes.len() as u64)
            .ok_or_else(limit)?;
        if next > self.execution.budget.output_bytes {
            return Err(limit());
        }
        self.output
            .write_all(bytes)
            .map_err(|e| invalid(format!("Could not write staged archive: {e}")))?;
        self.output_offset = next;
        Ok(next)
    }
}
impl ArchiveIo for Broker<'_> {
    fn output_token(&self) -> &str {
        &self.output_token
    }
    fn next_entry(&mut self) -> Result<Option<ArchiveEntry>> {
        let result = self.next();
        self.record(result)
    }
    fn read_entry(
        &mut self,
        token: &str,
        expected_offset: u64,
        max_bytes: u32,
    ) -> Result<FileReadResult> {
        let result = self.read(token, expected_offset, max_bytes);
        self.record(result)
    }
    fn finish_entry(&mut self, token: &str) -> Result<()> {
        let result = self.finish(token);
        self.record(result)
    }
    fn append_output(&mut self, token: &str, offset: u64, bytes: &[u8]) -> Result<u64> {
        let result = self.append(token, offset, bytes);
        self.record(result)
    }
}

pub(super) fn encode(
    output: &mut File,
    sources: Vec<Source>,
    excluded: &[PathBuf],
    context: &OperationContext,
    execution: ArchiveExecution<'_>,
) -> Result<HashMap<String, Evidence>> {
    execution.encoder.check_authorization()?;
    let roots = sources
        .into_iter()
        .map(|source| {
            let name = utf8(
                source
                    .path
                    .file_name()
                    .ok_or_else(|| changed(&source.path))?,
            )?
            .to_owned();
            let actual = resolved(&source.path)?;
            Ok(Pending {
                source,
                actual,
                name,
                depth: 1,
            })
        })
        .collect::<Result<VecDeque<_>>>()?;
    let mut broker = Broker {
        roots,
        stack: Vec::new(),
        current: None,
        evidence: HashMap::new(),
        names: HashSet::new(),
        excluded: excluded
            .iter()
            .map(|path| resolved(path))
            .collect::<Result<_>>()?,
        output,
        output_token: uuid::Uuid::new_v4().to_string(),
        output_offset: 0,
        input_bytes: 0,
        ended: false,
        failure: None,
        context,
        execution,
    };
    execution.encoder.encode(&mut broker, context)?;
    broker.check()?;
    if !broker.ended
        || broker.current.is_some()
        || !broker.stack.is_empty()
        || !broker.roots.is_empty()
    {
        return Err(invalid(
            "Archive encoder returned before finishing every input entry",
        ));
    }
    Ok(broker.evidence)
}

pub(super) fn commit_authorized<T>(
    execution: ArchiveExecution<'_>,
    context: &OperationContext,
    mut commit: impl FnMut() -> Result<T>,
) -> Result<T> {
    let mut result = None;
    execution.encoder.commit_authorized(&mut || {
        if result.is_some() {
            return Err(invalid("Archive commit may only execute once"));
        }
        context.cancel.check()?;
        result = Some(commit()?);
        Ok(())
    })?;
    result.ok_or_else(|| invalid("Archive provider did not authorize the final commit"))
}
