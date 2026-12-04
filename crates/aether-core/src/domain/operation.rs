use super::{AppError, ObjectIdentity, TaskState};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictStrategy {
    Abort,
    Replace,
    KeepBoth,
    Skip,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionKind {
    Copy,
    Move,
    Rename,
    CreateFile,
    CreateDirectory,
    Trash,
    Compress,
    Extract,
    Delete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ItemOutcome {
    Moved,
    Copied,
    CopiedCrossDevice,
    Renamed,
    Created,
    Trashed,
    SkippedSameDirectory,
    SkippedConflict,
    Failed,
    Cancelled,
    Deleted,
}
impl ItemOutcome {
    pub fn succeeded(self) -> bool {
        matches!(
            self,
            Self::Moved
                | Self::Copied
                | Self::CopiedCrossDevice
                | Self::Renamed
                | Self::Created
                | Self::Trashed
                | Self::Deleted
        )
    }
    pub fn skipped(self) -> bool {
        matches!(self, Self::SkippedSameDirectory | Self::SkippedConflict)
    }
    pub fn aggregate(self) -> &'static str {
        if self.succeeded() {
            "ok"
        } else if self.skipped() {
            "skipped"
        } else if self == Self::Cancelled {
            "cancelled"
        } else {
            "fail"
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UndoEligibility {
    Available,
    Unavailable(String),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UndoState {
    NotRequested,
    Running,
    Succeeded,
    Failed,
    Skipped,
    Cancelled,
    Unavailable,
}
impl UndoState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotRequested => "not-requested",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
            Self::Cancelled => "cancelled",
            Self::Unavailable => "unavailable",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OutputIdentity {
    #[serde(with = "super::path_serde")]
    pub path: PathBuf,
    pub identity: ObjectIdentity,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OperationEffect {
    pub operation_id: String,
    pub item_id: String,
    pub action: ActionKind,
    #[serde(with = "super::optional_path_serde")]
    pub source: Option<PathBuf>,
    #[serde(with = "super::optional_path_serde")]
    pub requested_destination: Option<PathBuf>,
    #[serde(with = "super::optional_path_serde")]
    pub actual_destination: Option<PathBuf>,
    pub source_before: Option<ObjectIdentity>,
    pub source_after: Option<ObjectIdentity>,
    pub destination_before: Option<ObjectIdentity>,
    pub destination_after: Option<ObjectIdentity>,
    #[serde(default)]
    pub source_parent_identity: Option<ObjectIdentity>,
    #[serde(default)]
    pub destination_parent_identity: Option<ObjectIdentity>,
    pub outcome: ItemOutcome,
    pub source_retained: bool,
    pub overwritten: bool,
    pub error: Option<AppError>,
    pub undo: UndoEligibility,
    pub undo_state: UndoState,
    pub outputs: Vec<OutputIdentity>,
    pub warnings: Vec<AppError>,
    #[serde(default)]
    pub undo_completed: Vec<super::Location>,
    #[serde(default)]
    pub undo_pending: Option<super::Location>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OperationResult {
    pub operation_id: String,
    pub state: TaskState,
    pub effects: Vec<OperationEffect>,
    pub warnings: Vec<AppError>,
}
