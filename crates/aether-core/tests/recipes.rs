//! 规则只描述意图，每次预览从本次绑定的范围重建本地文件计划。
mod support;
use aether_core::{
    AppErrorKind, ObjectIdentity, OperationContext, Settings, Store,
    plans::{
        execute_recorded_plan,
        recipes::{Action, Candidate, Filter, Period, Recipe, Size},
    },
    settings::recipes::{LIMIT, saved},
};
use chrono::{Datelike, Local};
use serde_json::json;
use std::{fs, path::Path};
use support::{TestAtomic, TestTrash};

fn create(root: &Path, name: &str, bytes: &[u8]) -> Candidate {
    let path = root.join(name);
    fs::write(&path, bytes).unwrap();
    Candidate {
        identity: ObjectIdentity::read(&path).unwrap(),
        path,
        kind: "kind-images",
        category: Some("图片".into()),
    }
}
fn recipe(action: Action) -> Recipe {
    Recipe {
        filter: Filter::default(),
        action,
    }
}
#[test]
fn previous_calendar_month_crosses_year_not_a_rolling_window() {
    let today = chrono::NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
    let december = chrono::NaiveDate::from_ymd_opt(2025, 12, 1).unwrap();
    assert!(Period::LastMonth.matches(december, today));
    assert!(!Period::LastMonth.matches(today, today));
    assert!(!Period::Today.matches(december, today));
}
#[test]
fn a_saved_rule_never_includes_inputs_grants_or_a_dangerous_action() {
    let mut settings = Settings::default();
    let rule = recipe(Action::MoveTo {
        folder: "收件箱".into(),
    });
    let key = "fileRecipes";
    assert!(saved(&settings).is_empty());
    let row = json!(rule);
    settings.set(key, json!([row])).unwrap();
    for (field, value) in [
        ("action", json!({"type":"trash"})),
        ("action", json!({"type":"byType","source":"input:0"})),
        ("action", json!({"type":"moveTo","folder":"../../other"})),
        (
            "action",
            json!({"type":"number","prefix":"bad/","digits":2}),
        ),
        ("action", json!({"type":"number","prefix":"ok_","digits":5})),
        ("filter", json!({"extension":"*.JPG"})),
        ("filter", json!({"name":"/Users/secret"})),
        ("filter", json!({"kind":""})),
        ("filter", json!({"autoExecute":true})),
        ("grants", json!(["selected-files.read"])),
        ("inputs", json!(["a"])),
    ] {
        let mut bad = row.clone();
        bad[field] = value;
        assert!(settings.set(key, json!([bad])).is_err(), "{bad}");
    }
    assert!(settings.set(key, json!([row, row])).is_err());
    let many: Vec<_> = (0..=LIMIT)
        .map(|n| {
            recipe(Action::MoveTo {
                folder: format!("group-{n}"),
            })
        })
        .collect();
    assert!(settings.set(key, json!(many)).is_err());
    assert_eq!(saved(&settings), [rule]);
}
#[test]
fn strict_filters_rebuild_for_the_new_scope_and_do_not_write_before_review() {
    let today = Local::now().date_naive();
    let rule = Recipe {
        filter: Filter {
            kind: Some("kind-images".into()),
            period: Period::ThisMonth,
            size: Some(Size {
                greater: true,
                bytes: 3,
            }),
            name: "sky".into(),
            extension: "jpg".into(),
        },
        action: Action::ByMonth {},
    };
    for suffix in ["A", "B"] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let files = [
            create(root, &format!("Sky{suffix}.JPG"), b"1234"),
            create(root, "Sky.jpeg", b"1234"),
            create(root, ".sky.jpg", b"1234"),
            create(root, "Sky2.jpg", b"123"),
            create(root, "Field.jpg", b"1234"),
        ];
        assert_eq!(files.iter().filter(|f| rule.matches(f, today)).count(), 1);
        let out = rule.preview(root, &files, today, "Month".into()).unwrap();
        assert_eq!(out.skipped.len(), 4);
        assert_eq!(out.plan.rows().len(), 2);
        assert!(out.plan.is_local());
        assert!(
            out.plan
                .preview()
                .iter()
                .any(|s| s.contains(&format!("Sky{suffix}.JPG")))
        );
        assert!(
            out.plan
                .preview()
                .iter()
                .any(|s| s.contains(&today.format("%Y-%m").to_string()))
        );
        assert_eq!(root.read_dir().unwrap().count(), 5);
        assert!(
            rule.preview(
                root,
                &files,
                today.with_year(today.year() + 1).unwrap(),
                "No hits".into()
            )
            .is_err()
        );
    }
}
#[test]
fn live_count_has_no_disk_dependency_and_accounts_for_unavailable_group_keys() {
    let dir = tempfile::tempdir().unwrap();
    let mut file = create(dir.path(), "A.jpg", b"image");
    let today = Local::now().date_naive();
    fs::remove_file(&file.path).unwrap();
    assert!(recipe(Action::ByType {}).matches(&file, today));
    file.category = None;
    assert!(!recipe(Action::ByType {}).matches(&file, today));
    assert!(recipe(Action::ByMonth {}).matches(&file, today));
    file.identity.modified.0 = i128::MAX;
    assert!(!recipe(Action::ByMonth {}).matches(&file, today));
    assert!(
        recipe(Action::MoveTo {
            folder: "Files".into()
        })
        .matches(&file, today)
    );
    file.identity.kind = aether_core::FileKind::Symlink;
    assert!(
        !recipe(Action::MoveTo {
            folder: "Files".into()
        })
        .matches(&file, today)
    );
}

#[test]
fn preview_and_confirm_both_reject_replaced_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let files = [create(root, "img.JPG", b"abc")];
    let rule = recipe(Action::Number {
        prefix: "Photo_".into(),
        digits: 2,
    });
    let preview = || rule.preview(root, &files, Local::now().date_naive(), "Photos".into());
    let plan = preview().unwrap().plan;
    assert!(plan.preview()[0].contains("Photo_01.JPG"));
    fs::write(&files[0].path, b"fresh").unwrap();
    assert_eq!(preview().unwrap_err().kind, AppErrorKind::SourceChanged);
    let results = execute_recorded_plan(
        &Store::open_memory().unwrap(),
        &plan.confirm(),
        &TestAtomic,
        &TestTrash::new(),
        &OperationContext::default(),
    );
    assert_eq!(results.unwrap_err().kind, AppErrorKind::SourceChanged);
    assert_eq!(fs::read(&files[0].path).unwrap(), b"fresh");
    assert!(!root.join("Photo_01.JPG").exists());
}
#[test]
fn group_reuses_only_real_folders_and_retains_collisions() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("图片")).unwrap();
    fs::write(root.join("图片/old.jpg"), b"keep").unwrap();
    let files = [
        create(root, "new.jpg", b"abc"),
        create(root, "old.jpg", b"another"),
    ];
    let today = Local::now().date_naive();
    for action in [
        Action::ByType {},
        Action::MoveTo {
            folder: "图片".into(),
        },
    ] {
        let preview = recipe(action)
            .preview(root, &files, today, "Pack".into())
            .unwrap();
        assert_eq!(preview.plan.rows().len(), 1);
        assert_eq!(preview.skipped, [root.join("old.jpg")]);
    }
    let outside = tempfile::tempdir().unwrap();
    assert!(
        recipe(Action::ByType {})
            .preview(outside.path(), &files, today, "Scope".into())
            .is_err()
    );
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(outside.path(), root.join("Other")).unwrap();
        assert!(
            recipe(Action::MoveTo {
                folder: "Other".into()
            })
            .preview(root, &files, today, "Symlink".into())
            .is_err()
        );
    }
    assert_eq!(fs::read(root.join("图片/old.jpg")).unwrap(), b"keep");
}
