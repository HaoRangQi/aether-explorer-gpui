use crate::{i18n::Language, state::projection::format_size};
use aether_core::{TaskState, transfer::TaskSnapshot};

pub(crate) fn visible_tasks(tasks: Vec<TaskSnapshot>) -> Vec<TaskSnapshot> {
    let (mut active, mut finished): (Vec<_>, Vec<_>) = tasks
        .into_iter()
        .partition(|task| !task.state.is_terminal());
    finished.sort_by(|a, b| {
        b.finished_at
            .cmp(&a.finished_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    active.extend(finished.into_iter().take(10));
    active
}

// 仅合并可比较的字节数。队列或扫描阶段总量未知时，不用项目数伪造总体百分比。
pub(super) fn overall_progress(tasks: &[TaskSnapshot]) -> Option<String> {
    let mut done = 0u64;
    let mut total = Some(0u64);
    let mut active = 0;
    for task in tasks.iter().filter(|t| !t.state.is_terminal()) {
        active += 1;
        let progress = &task.progress;
        done = done.saturating_add(progress.bytes_completed);
        total = total.and_then(|sum| {
            let bytes = progress.bytes_total?;
            if bytes == 0 || bytes < progress.bytes_completed {
                return None;
            }
            sum.checked_add(bytes)
        });
    }
    if active < 2 {
        return None;
    }
    match total {
        Some(total) => Some(format!(
            "{} / {} · {}%",
            format_size(Some(done)),
            format_size(Some(total)),
            u128::from(done) * 100 / u128::from(total)
        )),
        None if done > 0 => Some(format_size(Some(done))),
        None => None,
    }
}

pub(super) fn progress_fraction(task: &TaskSnapshot) -> Option<f32> {
    let byte_progress = task.progress.bytes_completed > 0
        || matches!(
            task.progress.phase.as_str(),
            "Preparing" | "Copying" | "Syncing"
        );
    task.progress
        .bytes_total
        .filter(|n| *n > 0)
        .map(|n| task.progress.bytes_completed as f32 / n as f32)
        .or_else(|| {
            task.progress
                .items_total
                .filter(|n| *n > 0 && !byte_progress)
                .map(|n| task.progress.items_completed as f32 / n as f32)
        })
        .map(|n| n.clamp(0., 1.))
}

pub(super) fn progress_text(task: &TaskSnapshot, language: Language) -> String {
    let mut parts = Vec::new();
    if task.progress.bytes_completed > 0 || task.progress.bytes_total.is_some() {
        let completed = format_size(Some(task.progress.bytes_completed));
        parts.push(match task.progress.bytes_total {
            Some(total) => format!("{completed} / {}", format_size(Some(total))),
            None => completed,
        });
    }
    if let Some(total) = task.progress.items_total {
        parts.push(format!(
            "{} / {} {}",
            task.progress.items_completed,
            total,
            if task.progress.phase == "Organizing" {
                language.text("步", "steps")
            } else {
                language.text("项", "items")
            }
        ));
    } else if task.progress.items_completed > 0 {
        parts.push(format!(
            "{} {}",
            task.progress.items_completed,
            language.text("项", "items")
        ));
    }
    if !task.state.is_terminal() {
        let phase = match task.progress.phase.as_str() {
            "Preparing" => language.text("正在准备", "Preparing"),
            "Copying" => language.text("正在复制", "Copying"),
            "Syncing" => language.text("正在同步到磁盘", "Syncing to disk"),
            "Compressing" => language.text("正在压缩", "Compressing"),
            "Extracting" => language.text("正在解压", "Extracting"),
            "Cleanup" => language.text("正在清理", "Cleaning up"),
            "Scanning" => language.text("正在扫描", "Scanning"),
            "Committed" => language.text("正在提交", "Committing"),
            "Moved" => language.text("正在移动", "Moving"),
            _ => String::new(),
        };
        if !phase.is_empty() {
            parts.push(phase);
        }
    }
    parts.join(" · ")
}

pub(super) fn task_status(task: &TaskSnapshot, language: Language) -> String {
    match task.state {
        TaskState::Queued => language.text("排队中", "Queued"),
        TaskState::Running => language.text("进行中", "In progress"),
        TaskState::Cancelling => language.text(
            "正在停止 · 等待读写与清理结束",
            "Stopping · waiting for I/O and cleanup",
        ),
        TaskState::Succeeded if matches!(task.progress.phase.as_str(), "Moved" | "Renamed") => {
            language.text(
                "已快速完成 · 文件系统元数据移动",
                "Completed quickly · filesystem metadata move",
            )
        }
        TaskState::Succeeded => language.text("已完成", "Completed"),
        TaskState::Partial => language.text("部分完成", "Partially completed"),
        TaskState::Failed => language.text("失败", "Failed"),
        TaskState::Cancelled => language.text("已取消", "Cancelled"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::{
        CancelToken, OperationResult, Progress, TaskState, transfer::TransferManager,
    };

    fn finish(manager: &TransferManager, id: &str) {
        manager.finish(
            id,
            OperationResult {
                operation_id: id.into(),
                state: TaskState::Succeeded,
                effects: vec![],
                warnings: vec![],
            },
        );
    }

    #[test]
    fn fast_completed_tasks_remain_visible_after_the_active_badge_disappears() {
        let manager = TransferManager::new();
        manager.register("fast", "Copy", CancelToken::new());
        manager.start("fast").unwrap();
        finish(&manager, "fast");
        let tasks = visible_tasks(manager.snapshot());
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].state, TaskState::Succeeded);
    }

    #[test]
    fn panel_keeps_every_active_task_and_only_the_ten_latest_finished_tasks() {
        let manager = TransferManager::new();
        for index in 0..12 {
            let id = format!("finished-{index:02}");
            manager.register(&id, "Copy", CancelToken::new());
            finish(&manager, &id);
        }
        for id in ["active-a", "active-b"] {
            manager.register(id, "Copy", CancelToken::new());
        }
        let tasks = visible_tasks(manager.snapshot());
        assert_eq!(tasks.len(), 12);
        assert!(tasks[..2].iter().all(|task| !task.state.is_terminal()));
        assert_eq!(tasks[2].id, "finished-11");
        assert_eq!(tasks[11].id, "finished-02");
        assert_eq!(manager.snapshot().len(), 14);
    }

    #[test]
    fn copy_text_keeps_bytes_items_and_phase_visible_together() {
        let manager = TransferManager::new();
        manager.register("copy", "Copy", CancelToken::new());
        manager.report(
            "copy",
            Progress {
                bytes_completed: 1024,
                bytes_total: Some(4096),
                items_completed: 1,
                items_total: Some(3),
                phase: "Syncing".into(),
            },
        );
        let task = manager.task("copy").unwrap();
        let text = progress_text(&task, Language::English);
        assert!(text.contains("1.0 KB / 4.0 KB"), "{text}");
        assert!(text.contains("1 / 3 items"), "{text}");
        assert!(text.contains("Syncing"), "{text}");
    }

    #[test]
    fn organizing_shows_completed_steps_instead_of_partial_file_bytes() {
        let manager = TransferManager::new();
        manager.register("organize", "Organize", CancelToken::new());
        manager.report(
            "organize",
            Progress {
                items_completed: 2,
                items_total: Some(4),
                phase: "Organizing".into(),
                ..Default::default()
            },
        );
        let task = manager.task("organize").unwrap();
        assert_eq!(progress_text(&task, Language::English), "2 / 4 steps");
        assert_eq!(progress_fraction(&task), Some(0.5));
    }

    #[test]
    fn overall_progress_weights_bytes_and_never_guesses_unknown_totals() {
        let manager = TransferManager::new();
        for (id, size) in [("a", 1024), ("b", 3072)] {
            manager.register(id, id, CancelToken::new());
            manager.report(
                id,
                Progress {
                    bytes_completed: 512,
                    bytes_total: Some(size),
                    ..Default::default()
                },
            );
        }
        assert_eq!(
            overall_progress(&manager.snapshot()).as_deref(),
            Some("1.0 KB / 4.0 KB · 25%")
        );
        manager.register("scan", "Scan", CancelToken::new());
        assert_eq!(
            overall_progress(&manager.snapshot()).as_deref(),
            Some("1.0 KB")
        );
        manager.cancel("scan").unwrap();
        assert!(
            overall_progress(&manager.snapshot())
                .unwrap()
                .ends_with("25%")
        );
        manager.cancel("a").unwrap();
        assert!(overall_progress(&manager.snapshot()).is_none());
    }

    #[test]
    fn unknown_directory_bytes_keep_progress_indeterminate() {
        let manager = TransferManager::new();
        manager.register("copy", "Copy", CancelToken::new());
        manager.report(
            "copy",
            Progress {
                bytes_completed: 1024,
                bytes_total: None,
                items_completed: 0,
                items_total: Some(1),
                phase: "Copying".into(),
            },
        );
        let task = manager.task("copy").unwrap();
        assert!(progress_fraction(&task).is_none());
        let text = progress_text(&task, Language::English);
        assert!(text.contains("1.0 KB"), "{text}");
        assert!(text.contains("0 / 1 items"), "{text}");
        assert!(text.contains("Copying"), "{text}");
    }
}
