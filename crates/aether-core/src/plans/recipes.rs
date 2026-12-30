//! 可重用的本地规则只存条件与动作。源路径、身份和计划只在本次审阅时绑定。
use super::{Numbering, SortPreview, invalid, leaf};
use crate::{AppError, AppErrorKind, FileKind, ObjectIdentity, Result};
use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Period {
    #[default]
    Any,
    Today,
    ThisMonth,
    LastMonth,
}
impl Period {
    pub fn matches(self, day: NaiveDate, today: NaiveDate) -> bool {
        match self {
            Self::Any => true,
            Self::Today => day == today,
            Self::ThisMonth => day.year() == today.year() && day.month() == today.month(),
            Self::LastMonth => today
                .with_day(1)
                .and_then(|d| d.pred_opt())
                .is_some_and(|d| d.year() == day.year() && d.month() == day.month()),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub greater: bool,
    pub bytes: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Filter {
    pub kind: Option<String>,
    pub period: Period,
    pub size: Option<Size>,
    pub name: String,
    pub extension: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    ByType {},
    ByMonth {},
    MoveTo { folder: String },
    Number { prefix: String, digits: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub filter: Filter,
    pub action: Action,
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub path: PathBuf,
    pub identity: ObjectIdentity,
    /// 与当前面板的类型筛选共用稳定 ID，归档时才使用本地化的文件夹名。
    pub kind: &'static str,
    pub category: Option<String>,
}

impl Candidate {
    fn modified_day(&self) -> Option<NaiveDate> {
        i64::try_from(self.identity.modified.0).ok().map(|n| {
            chrono::DateTime::from_timestamp_nanos(n)
                .with_timezone(&Local)
                .date_naive()
        })
    }
}

fn literal(value: &str) -> Result<()> {
    if value.trim() != value
        || value.is_empty()
        || value.len() > 192
        || value.starts_with('.')
        || value.contains(['「', '」', '“', '”', '"', ':'])
        || value
            .chars()
            .any(|c| matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
    {
        return Err(invalid("Expected a visible single name"));
    }
    leaf(value)
}
impl Filter {
    fn accepts(&self, file: &Candidate, day: Option<NaiveDate>, today: NaiveDate) -> bool {
        if file.identity.kind != FileKind::File
            || self.kind.as_deref().is_some_and(|id| file.kind != id)
        {
            return false;
        }
        let Some(name) = file.path.file_name().and_then(|s| s.to_str()) else {
            return false;
        };
        if name.starts_with('.')
            || (!self.name.is_empty() && !name.to_lowercase().contains(&self.name.to_lowercase()))
        {
            return false;
        }
        if !self.extension.is_empty()
            && !file
                .path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(&self.extension))
        {
            return false;
        }
        if let Some(size) = self.size {
            let n = file.identity.size_bytes;
            if (size.greater && n <= size.bytes) || (!size.greater && n >= size.bytes) {
                return false;
            }
        }
        self.period == Period::Any || day.is_some_and(|day| self.period.matches(day, today))
    }
}
impl Recipe {
    pub fn validate(&self) -> Result<()> {
        let f = &self.filter;
        if f.kind.as_deref().is_some_and(|v| {
            !v.starts_with("kind-")
                || !(6..=48).contains(&v.len())
                || !v.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
        }) || f.extension.len() > 32
            || !f
                .extension
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        {
            return Err(invalid("Invalid recipe type or extension"));
        }
        if !f.name.is_empty() {
            literal(&f.name)?;
        }
        match &self.action {
            Action::MoveTo { folder } => literal(folder),
            Action::Number { prefix, digits } => {
                if !(1..=4).contains(digits) {
                    return Err(invalid("Use 1–4 digits"));
                }
                literal(prefix)
            }
            _ => Ok(()),
        }
    }

    /// 只用当前范围已捕获的元数据，匹配数不包含对目标冲突的猜测。
    pub fn matches(&self, file: &Candidate, today: NaiveDate) -> bool {
        let day = if self.filter.period != Period::Any || matches!(self.action, Action::ByMonth {})
        {
            file.modified_day()
        } else {
            None
        };
        self.accepts(file, day, today)
    }

    fn accepts(&self, file: &Candidate, day: Option<NaiveDate>, today: NaiveDate) -> bool {
        self.filter.accepts(file, day, today)
            && match self.action {
                Action::ByType {} => file.category.is_some(),
                Action::ByMonth {} => day.is_some(),
                _ => true,
            }
    }

    /// 接受窗口捕获的候选，不自行枚举目录。未选中的文件不可能被规则追加。
    pub fn preview(
        &self,
        root: &Path,
        files: &[Candidate],
        today: NaiveDate,
        summary: String,
    ) -> Result<SortPreview> {
        self.validate()?;
        if !root.is_absolute() || files.len() > 5000 {
            return Err(invalid("Invalid recipe scope"));
        }
        let mut expected = HashMap::new();
        let mut groups = Vec::new();
        let mut paths = Vec::new();
        let mut skipped = Vec::new();
        for file in files {
            let path = &file.path;
            if path.parent() != Some(root) || expected.insert(path, &file.identity).is_some() {
                return Err(invalid(
                    "Expected distinct direct children of the current folder",
                ));
            }
            let day = file.modified_day();
            if !self.accepts(file, day, today) {
                skipped.push(path.clone());
                continue;
            }
            let destination = match &self.action {
                Action::ByType {} => file.category.clone(),
                Action::ByMonth {} => day.map(|date| date.format("%Y-%m").to_string()),
                Action::MoveTo { folder } => Some(folder.clone()),
                Action::Number { .. } => {
                    paths.push(path.clone());
                    continue;
                }
            };
            if let Some(label) = destination {
                groups.push((path.clone(), label));
            } else {
                skipped.push(path.clone());
            }
        }
        if paths.is_empty() && groups.is_empty() {
            return Err(invalid("No files match this recipe").with_code("recipes.no_match"));
        }
        let plan = if let Action::Number { prefix, digits } = &self.action {
            Numbering {
                prefix: prefix.clone(),
                digits: *digits,
            }
            .preview(&paths, summary)?
        } else {
            let result = SortPreview::by_kind(root, &groups, summary)?;
            skipped.extend(result.skipped);
            result.plan
        };
        // 过滤依据来自打开窗口时的元数据。预检捕获到的对象必须仍是同一批文件。
        for input in &plan.inputs.inputs {
            if expected.get(&input.path).copied() != Some(&input.identity) {
                return Err(
                    AppError::new(AppErrorKind::SourceChanged, "A recipe input changed")
                        .at(&input.path),
                );
            }
        }
        Ok(SortPreview { plan, skipped })
    }
}
