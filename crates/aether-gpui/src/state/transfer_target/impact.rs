//! 只描述本批顶层项目，不持有可提交的计划。碰撞按目标路径分组，不按文件名猜测来源。
use crate::i18n::Language;
use aether_core::{
    ConflictStrategy,
    operations::{FileOperation, OperationPlan},
};
use std::collections::HashSet;

#[derive(Clone, Copy, Default)]
pub(crate) struct TransferImpact {
    moving: bool,
    selected: usize,
    existing: usize,
    repeated: usize,
    unchanged: usize,
    overlaps_source: bool,
}

impl TransferImpact {
    pub fn from_plan(plan: &OperationPlan) -> Self {
        let mut impact = Self {
            moving: matches!(plan.operation(), FileOperation::Move { .. }),
            selected: plan.items().len(),
            ..Self::default()
        };
        let mut seen = HashSet::new();
        for item in plan.items() {
            if item.source == item.destination
                || item
                    .source_identity
                    .as_ref()
                    .zip(item.destination_identity.as_ref())
                    .is_some_and(|(source, target)| source.same_object(target))
            {
                impact.overlaps_source = true;
            }
            if impact.moving && item.source == item.destination {
                impact.unchanged += 1;
            } else if !seen.insert(&item.destination) {
                impact.repeated += 1;
            } else if item.destination_identity.is_some() {
                impact.existing += 1;
            }
        }
        impact
    }

    pub fn has_conflicts(self) -> bool {
        self.existing + self.repeated > 0
    }

    pub fn can_replace(self) -> bool {
        !self.overlaps_source && self.repeated == 0
    }

    pub fn transferred(self, strategy: ConflictStrategy) -> usize {
        let incoming = self.selected - self.unchanged;
        if strategy == ConflictStrategy::Skip {
            incoming - self.existing - self.repeated
        } else {
            incoming
        }
    }

    pub fn counts(self, language: Language) -> String {
        let new = self.transferred(ConflictStrategy::Skip);
        let mut text = language
            .text(
                "已选 {count} 项 · 新增 {new}",
                "{count} selected · {new} new",
            )
            .replace("{count}", &self.selected.to_string())
            .replace("{new}", &new.to_string());
        for (n, zh, en) in [
            (self.existing, "同名 {count}", "{count} existing"),
            (
                self.repeated,
                "来源重名 {count}",
                "{count} source duplicates",
            ),
            (self.unchanged, "原地不动 {count}", "{count} already here"),
        ] {
            if n > 0 {
                text.push_str(" · ");
                text.push_str(&language.text(zh, en).replace("{count}", &n.to_string()));
            }
        }
        text
    }

    pub fn consequence(self, strategy: ConflictStrategy, language: Language) -> String {
        use ConflictStrategy::*;
        if strategy == Abort && self.has_conflicts() {
            return self.choice_hint(language);
        }
        let n = self.transferred(strategy);
        let conflicts = self.existing + self.repeated;
        let mut text = if self.moving {
            language.text("预计移动 {count} 项", "Move {count}")
        } else {
            language.text("预计复制 {count} 项", "Copy {count}")
        }
        .replace("{count}", &n.to_string());
        if conflicts > 0 {
            let effect = match strategy {
                Skip => language.text("跳过 {count} 项", "skip {count}"),
                KeepBoth => language.text("自动改名 {count} 项", "rename {count} incoming"),
                Replace => language.text(
                    "替换 {count} 项，无法撤销",
                    "replace {count}; overwriting cannot be undone",
                ),
                Abort => unreachable!(),
            };
            text.push_str(" · ");
            text.push_str(&effect.replace("{count}", &conflicts.to_string()));
        }
        if !self.moving {
            text.push_str(" · ");
            text.push_str(&language.text("保留源文件", "originals kept"));
        } else if strategy == Skip && conflicts > 0 {
            text.push_str(&language.text("，留在原处", "; skipped items stay put"));
        }
        text
    }

    fn choice_hint(self, language: Language) -> String {
        if self.repeated > 0 {
            language.text("来源之间有重名。选“保留两者”会自动改名，选“跳过”只传送名称未被占用的项目。", "Sources share a name. Keep both renames incoming items; Skip uses only free names.")
        } else if self.overlaps_source {
            language.text(
                "不能用文件替换自身，请选择保留两者或跳过。",
                "A file cannot replace itself. Choose Keep both or Skip.",
            )
        } else {
            language.text("保留两者会自动改名。替换会覆盖目标里的同名项目，无法撤销。", "Keep both renames incoming items. Replacing overwrites existing items and cannot be undone.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language::{Chinese, English};
    use aether_core::{ConflictStrategy::*, ObjectIdentity, operations::prepare_transfer};
    use std::fs;

    #[test]
    fn review_counts_top_level_items_and_predicts_each_strategy() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        fs::create_dir(&out).unwrap();
        fs::write(out.join("c"), "old").unwrap();
        let sources = ["a", "b", "c"].map(|name| {
            let p = dir.path().join(name);
            fs::write(&p, name).unwrap();
            let id = ObjectIdentity::read(&p).unwrap();
            (p, id)
        });
        for moving in [false, true] {
            let plan = prepare_transfer(&sources, out.clone(), moving, Skip).unwrap();
            let review = TransferImpact::from_plan(&plan);
            assert_eq!(review.counts(Chinese), "已选 3 项 · 新增 2 · 同名 1");
            assert!(review.counts(English).contains("3 selected"));
            assert!(review.can_replace());
            assert!(review.consequence(Skip, Chinese).contains(if moving {
                "移动 2 项"
            } else {
                "复制 2 项"
            }));
            assert!(review.consequence(Skip, Chinese).contains("跳过 1"));
            assert!(review.consequence(KeepBoth, Chinese).contains("自动改名 1"));
            assert!(review.consequence(Replace, Chinese).contains("替换 1"));
            assert!(
                review
                    .consequence(Replace, English)
                    .contains("cannot be undone")
            );
            assert_eq!(review.transferred(Skip), 2);
            assert_eq!(review.transferred(KeepBoth), 3);
        }
        assert_eq!(fs::read(out.join("c")).unwrap(), b"old");
    }

    #[test]
    fn two_sources_sharing_a_name_are_not_two_replacements() {
        let dir = tempfile::tempdir().unwrap();
        let sources = ["one", "two"].map(|folder| {
            let parent = dir.path().join(folder);
            fs::create_dir(&parent).unwrap();
            let p = parent.join("a");
            fs::write(&p, folder).unwrap();
            let id = ObjectIdentity::read(&p).unwrap();
            (p, id)
        });
        let out = dir.path().to_owned();
        for exists in [false, true] {
            if exists {
                fs::write(out.join("a"), "old").unwrap();
            }
            let plan = prepare_transfer(&sources, out.clone(), false, Skip).unwrap();
            let review = TransferImpact::from_plan(&plan);
            assert!(!review.can_replace());
            assert!(review.counts(Chinese).contains("来源重名 1"));
            assert_eq!(review.existing, usize::from(exists));
            assert_eq!(review.transferred(Skip), usize::from(!exists));
            assert_eq!(review.transferred(KeepBoth), 2);
            assert!(prepare_transfer(&sources, out.clone(), false, Replace).is_err());
        }
    }

    #[test]
    fn moving_in_place_is_unchanged_and_copy_cannot_replace_itself() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a");
        fs::write(&p, "source").unwrap();
        let sources = [(p.clone(), ObjectIdentity::read(&p).unwrap())];
        for moving in [false, true] {
            let plan = prepare_transfer(&sources, dir.path().to_owned(), moving, Skip).unwrap();
            let review = TransferImpact::from_plan(&plan);
            assert_eq!(review.has_conflicts(), !moving);
            assert_eq!(review.transferred(Skip), 0);
            assert_eq!(review.transferred(KeepBoth), usize::from(!moving));
            assert!(!review.can_replace());
            if moving {
                assert!(review.counts(Chinese).contains("原地不动 1"));
            }
        }
    }
}
