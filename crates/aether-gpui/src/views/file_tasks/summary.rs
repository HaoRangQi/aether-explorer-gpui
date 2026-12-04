//! 通知与历史使用同一份实际执行结果，撤销不再沿用原操作的成功数。
use crate::{i18n::Language, state::transfer_target::FileTaskKind};
use aether_core::{AppError, ItemOutcome, OperationEffect, OperationResult, UndoState};

#[derive(Default)]
pub(crate) struct ResultSummary {
    pub succeeded: usize,
    pub skipped: usize,
    pub cancelled: usize,
    pub failed: usize,
}

impl ResultSummary {
    pub fn new(effects: &[OperationEffect], kind: FileTaskKind) -> Self {
        let mut summary = Self::default();
        for effect in effects {
            if kind == FileTaskKind::Undo {
                match effect.undo_state {
                    UndoState::Succeeded => summary.succeeded += 1,
                    UndoState::Failed => summary.failed += 1,
                    UndoState::Cancelled => summary.cancelled += 1,
                    UndoState::Skipped | UndoState::Unavailable => summary.skipped += 1,
                    UndoState::NotRequested | UndoState::Running => {}
                }
            } else {
                match effect.outcome {
                    outcome if outcome.succeeded() => summary.succeeded += 1,
                    outcome if outcome.skipped() => summary.skipped += 1,
                    ItemOutcome::Failed => summary.failed += 1,
                    ItemOutcome::Cancelled => summary.cancelled += 1,
                    _ => {}
                }
            }
        }
        summary
    }

    pub fn message(&self, language: Language, kind: FileTaskKind, include_failure: bool) -> String {
        let done = if kind == FileTaskKind::Undo {
            language.text("已撤销", "Undone")
        } else {
            language.text("完成", "Done")
        };
        let mut parts = vec![format!("{done} {}", self.succeeded)];
        for (count, zh, en) in [
            (self.skipped, "跳过", "skipped"),
            (self.cancelled, "取消", "cancelled"),
        ] {
            if count > 0 {
                parts.push(format!("{} {count}", language.text(zh, en)));
            }
        }
        if include_failure && self.failed > 0 {
            parts.push(self.failure(language));
        }
        parts.join(" · ")
    }

    pub fn failure(&self, language: Language) -> String {
        format!("{} {}", language.text("失败", "failed"), self.failed)
    }
}

pub(crate) fn errors(result: &OperationResult, kind: FileTaskKind) -> Vec<&AppError> {
    let mut errors = Vec::new();
    for effect in &result.effects {
        if kind == FileTaskKind::Undo {
            if effect.undo_state == UndoState::Failed {
                errors.extend(effect.warnings.last());
            }
        } else {
            errors.extend(effect.error.as_ref());
            errors.extend(effect.warnings.iter());
        }
    }
    errors.extend(result.warnings.iter());
    errors
}
