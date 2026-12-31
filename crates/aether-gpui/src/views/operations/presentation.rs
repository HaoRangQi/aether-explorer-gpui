use crate::i18n::Language;
use aether_core::{ActionKind, ItemOutcome, OperationEffect, history::HistorySession};
use std::path::Path;

pub(super) fn category_label(category: &str, language: Language) -> String {
    let (zh, en) = match category {
        "copy" => ("复制", "Copy"),
        "move" => ("移动", "Move"),
        "rename" => ("重命名", "Rename"),
        "create-file" => ("新建文件", "Create file"),
        "create-folder" => ("新建文件夹", "Create folder"),
        "trash" => ("移到废纸篓", "Move to Trash"),
        "delete" => ("永久删除", "Delete permanently"),
        "compress" => ("压缩", "Compress"),
        "decompress" => ("解压缩", "Extract"),
        "batch" => ("批量操作", "Batch operation"),
        _ => ("文件操作", "File operation"),
    };
    language.text(zh, en)
}

pub(super) fn category_icon(category: &str) -> &'static str {
    match category {
        "copy" => "content_copy",
        "move" => "drive_file_move",
        "rename" => "edit",
        "create-file" => "note_add",
        "create-folder" => "create_new_folder",
        "trash" => "delete",
        "delete" => "delete_forever",
        "compress" | "decompress" => "folder_zip",
        _ => "history",
    }
}

pub(super) fn status_label(status: &str, language: Language) -> String {
    let (zh, en) = match status {
        "success" => ("已完成", "Completed"),
        "partial" => ("部分完成", "Partially completed"),
        "failed" => ("失败", "Failed"),
        "cancelled" => ("已取消", "Cancelled"),
        "undone" => ("已撤销", "Undone"),
        "undo_partial" => ("部分撤销", "Partially undone"),
        "undo_failed" => ("撤销失败", "Undo failed"),
        _ => ("已记录", "Recorded"),
    };
    language.text(zh, en)
}

pub(super) fn outcome_label(outcome: ItemOutcome, language: Language) -> String {
    use ItemOutcome::*;
    let (zh, en) = match outcome {
        Moved => ("已移动", "Moved"),
        Copied => ("已复制", "Copied"),
        CopiedCrossDevice => ("已复制，源保留", "Copied, source kept"),
        Renamed => ("已重命名", "Renamed"),
        Created => ("已创建", "Created"),
        Trashed => ("已移到废纸篓", "Moved to Trash"),
        Deleted => ("已永久删除", "Permanently deleted"),
        SkippedSameDirectory => ("同目录，已跳过", "Skipped: same folder"),
        SkippedConflict => ("冲突，已跳过", "Skipped: name conflict"),
        Failed => ("失败", "Failed"),
        Cancelled => ("已取消", "Cancelled"),
    };
    language.text(zh, en)
}

pub(super) fn undo_reason(reason: &str, language: Language) -> &str {
    #[cfg(windows)]
    if reason == "The trash service does not provide a verified restoration identifier" {
        return if language == Language::English {
            "Restore the item from the Windows Recycle Bin"
        } else {
            "请在 Windows 回收站中恢复"
        };
    }
    if language == Language::English {
        return reason;
    }
    match reason {
        "Operation has not committed" => "操作尚未完成",
        "The operation replaced an existing item" => "操作替换了已有项目",
        "Permanently deleted items cannot be restored" => "永久删除的项目无法恢复",
        "The trash service does not provide a verified restoration identifier" => {
            "请到 Finder 废纸篓中恢复"
        }
        "The committed object identity is unavailable" => "无法确认操作后的项目身份",
        "Legacy history has no verified object identities or actual destinations" => {
            "旧版历史没有可验证的对象身份和实际目标"
        }
        "The output inventory exceeds 2000 items" => "输出项目超过 2000 项",
        "A previous undo was interrupted; inspect the recorded pending item before proceeding" => {
            "上次撤销已中断，请先检查记录中的待处理项目"
        }
        _ => reason,
    }
}

fn filename(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

pub(super) fn effect_path(effect: &OperationEffect, full: bool) -> String {
    let display = |path: &Path| {
        if full {
            path.display().to_string()
        } else {
            filename(path)
        }
    };
    if effect.action == ActionKind::Trash {
        return effect.source.as_deref().map(display).unwrap_or_default();
    }
    let destination = effect
        .actual_destination
        .as_deref()
        .or(effect.requested_destination.as_deref());
    match (effect.source.as_deref(), destination) {
        (Some(source), Some(destination)) => {
            let target = if !full && matches!(effect.action, ActionKind::Copy | ActionKind::Move) {
                destination
                    .parent()
                    .map(|parent| parent.display().to_string())
                    .unwrap_or_else(|| display(destination))
            } else {
                display(destination)
            };
            format!("{} → {target}", display(source))
        }
        (Some(source), None) => display(source),
        (None, Some(destination)) => display(destination),
        (None, None) => String::new(),
    }
}

pub(super) fn record_summary(record: &HistorySession, language: Language) -> String {
    match record.effects.as_slice() {
        [] => record.title.clone(),
        [effect] => effect_path(effect, false),
        effects => {
            let count = effects.len();
            let destination = effects
                .first()
                .filter(|effect| effect.action != ActionKind::Trash)
                .and_then(|effect| {
                    effect
                        .actual_destination
                        .as_deref()
                        .or(effect.requested_destination.as_deref())
                })
                .and_then(Path::parent);
            let shared = destination.filter(|target| {
                effects.iter().all(|effect| {
                    effect
                        .actual_destination
                        .as_deref()
                        .or(effect.requested_destination.as_deref())
                        .and_then(Path::parent)
                        == Some(*target)
                })
            });
            let items = if language == Language::Chinese {
                format!("{count} 项")
            } else {
                format!("{count} items")
            };
            shared
                .map(|target| format!("{items} → {}", target.display()))
                .unwrap_or(items)
        }
    }
}

pub(super) fn result_counts(record: &HistorySession, language: Language) -> String {
    let kind = if matches!(
        record.status.as_str(),
        "undone" | "undo_failed" | "undo_partial"
    ) {
        crate::state::transfer_target::FileTaskKind::Undo
    } else {
        crate::state::transfer_target::FileTaskKind::Apply
    };
    let counts = super::super::file_tasks::summary::ResultSummary::new(&record.effects, kind);
    let mut message = counts.message(language, kind, true);
    if record.effects.iter().any(|effect| {
        effect
            .error
            .as_ref()
            .is_some_and(|error| error.code == "PartiallyDeleted")
    }) {
        message.push_str(" · ");
        message.push_str(&language.text(
            "部分已删除，剩余项目保留",
            "Partially deleted; remaining items kept",
        ));
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::{UndoEligibility, UndoState};

    fn effect(action: ActionKind, source: &str, destination: &str) -> OperationEffect {
        OperationEffect {
            operation_id: "op".into(),
            item_id: "item".into(),
            action,
            source: Some(source.into()),
            requested_destination: Some(destination.into()),
            actual_destination: Some(destination.into()),
            source_before: None,
            source_after: None,
            destination_before: None,
            destination_after: None,
            source_parent_identity: None,
            destination_parent_identity: None,
            outcome: ItemOutcome::Renamed,
            source_retained: false,
            overwritten: false,
            error: None,
            undo: UndoEligibility::Available,
            undo_state: UndoState::NotRequested,
            outputs: Vec::new(),
            warnings: Vec::new(),
            undo_completed: Vec::new(),
            undo_pending: None,
        }
    }

    #[test]
    fn presentation_localizes_machine_states_and_keeps_user_names() {
        let item = effect(ActionKind::Rename, "/a/failed.txt", "/a/succeeded.txt");
        assert_eq!(effect_path(&item, false), "failed.txt → succeeded.txt");
        assert_eq!(status_label("success", Language::Chinese), "已完成");
        assert_eq!(
            outcome_label(ItemOutcome::SkippedConflict, Language::Chinese),
            "冲突，已跳过"
        );
        assert_eq!(category_label("rename", Language::English), "Rename");
        assert_eq!(
            undo_reason(
                "Permanently deleted items cannot be restored",
                Language::Chinese
            ),
            "永久删除的项目无法恢复"
        );
        assert_eq!(
            undo_reason("custom failed.txt", Language::Chinese),
            "custom failed.txt"
        );
        let record = HistorySession {
            id: "op".into(),
            title: "文件操作".into(),
            summary: "1 succeeded, 0 skipped, 0 failed".into(),
            source: "manual".into(),
            category: "rename".into(),
            status: "success".into(),
            origin: "Native".into(),
            timestamp_ms: 0,
            revision: 1,
            can_undo: true,
            effects: vec![item],
            legacy_details: None,
            plugin_provenance: None,
        };
        assert_eq!(
            record_summary(&record, Language::Chinese),
            "failed.txt → succeeded.txt"
        );
        assert_eq!(result_counts(&record, Language::Chinese), "完成 1");
    }

    #[test]
    fn receipts_show_only_committed_replacements_and_actual_delete_kind() {
        use crate::{
            state::transfer_target::FileTaskKind::Apply, views::file_tasks::summary::ResultSummary,
        };
        let mut ok = effect(ActionKind::Copy, "/a/c", "/b/c");
        ok.outcome = ItemOutcome::Copied;
        ok.overwritten = true;
        let mut failed = ok.clone();
        failed.outcome = ItemOutcome::Failed;
        let mut skipped = ok.clone();
        skipped.outcome = ItemOutcome::SkippedConflict;
        let counts = ResultSummary::new(&[ok.clone(), failed, skipped], Apply);
        assert_eq!(
            counts.message(Language::Chinese, Apply, true),
            "已复制 1 · 其中替换 1 · 跳过 1 · 失败 1"
        );
        ok.overwritten = false;
        ok.outcome = ItemOutcome::Trashed;
        ok.action = ActionKind::Trash;
        ok.undo = UndoEligibility::Unavailable("No receipt".into());
        let counts = ResultSummary::new(std::slice::from_ref(&ok), Apply);
        assert_eq!(
            counts.message(Language::Chinese, Apply, false),
            "已移到废纸篓 1"
        );
        ok.outcome = ItemOutcome::Deleted;
        ok.action = ActionKind::Delete;
        let counts = ResultSummary::new(&[ok], Apply);
        assert_eq!(
            counts.message(Language::English, Apply, false),
            "Permanently deleted 1"
        );
    }

    #[test]
    fn undo_summary_uses_restore_results_instead_of_the_original_success() {
        let mut restored = effect(ActionKind::Trash, "/a/one.txt", "/trash/one.txt");
        restored.outcome = ItemOutcome::Trashed;
        restored.undo_state = UndoState::Succeeded;
        let mut failed = restored.clone();
        failed.undo_state = UndoState::Failed;
        let record = HistorySession {
            id: "undo".into(),
            title: "Trash".into(),
            summary: String::new(),
            source: "manual".into(),
            category: "trash".into(),
            status: "undo_partial".into(),
            origin: "Native".into(),
            timestamp_ms: 0,
            revision: 2,
            can_undo: true,
            effects: vec![restored, failed],
            legacy_details: None,
            plugin_provenance: None,
        };
        assert_eq!(
            result_counts(&record, Language::Chinese),
            "已撤销 1 · 失败 1"
        );
    }
}
