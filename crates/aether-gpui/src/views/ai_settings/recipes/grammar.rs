//! 解析器只识别能完整解释的一条本地规则。未识别的限定词不能被忽略，也不能当作“全部”。
use super::super::search::{Query, size_label};
use crate::state::categories::KINDS;
use aether_core::plans::recipes::{Action, Filter, Period, Recipe, Size};

fn quotes(s: &str) -> Option<(&str, &str)> {
    let end = match s.chars().next()? {
        '「' => '」',
        '“' => '”',
        '『' => '』',
        '"' => '"',
        _ => return None,
    };
    let first = s.chars().next()?.len_utf8();
    let (value, tail) = s[first..].split_once(end)?;
    (!value.is_empty()).then_some((value, tail))
}

const VERBS: [&str; 11] = [
    "重命名为",
    "改名为",
    "重命名成",
    "改成",
    "移动到",
    "整理到",
    "归档到",
    "移至",
    "移到",
    "放入",
    "放到",
];

// 引号中的动作词是名称的一部分。只用最靠前的动作拆分，目标不能吞掉第二条命令。
fn first_verb<'a>(input: &str, verbs: &'a [&str]) -> Option<(usize, &'a str)> {
    let mut rest = input;
    loop {
        let offset = input.len() - rest.len();
        let plain = rest.split(['「', '“', '『', '"']).next()?;
        if let Some((pos, verb)) = verbs
            .iter()
            .filter_map(|&v| plain.find(v).map(|i| (i, v)))
            .min_by_key(|(i, _)| *i)
        {
            return Some((offset + pos, verb));
        }
        rest = quotes(&rest[plain.len()..])?.1;
    }
}

fn argument(s: &str) -> Option<&str> {
    let s = s.trim();
    if let Some((value, tail)) = quotes(s) {
        return tail.trim().is_empty().then_some(value);
    }
    // 多词或带动作词的目录必须放在引号内，拒绝把第二个操作误解为名称。
    (!s.is_empty()
        && !s.contains(char::is_whitespace)
        && !s.contains([
            '，', ',', ';', '；', '。', '、', '>', '<', '&', '|', '「', '」', '“', '”', '『', '』',
            '"',
        ])
        && !VERBS.iter().any(|w| s.contains(w))
        && ![
            "然后",
            "并且",
            "删除",
            "重命名",
            "覆盖",
            "再把",
            "改名",
            "压缩",
            "复制",
            "按月",
            "按类型",
            "按修改月份",
            "按文件类型",
            "上传",
            "移动",
            "清空",
        ]
        .iter()
        .any(|w| s.contains(w)))
    .then_some(s)
}

fn number(s: &str) -> Option<Action> {
    let s = s.trim();
    let (prefix, tail) =
        if let Some((value, tail)) = quotes(s).filter(|(_, tail)| !tail.trim().is_empty()) {
            (value, tail.trim())
        } else {
            let value = argument(s)?;
            let prefix = value.trim_end_matches(|c: char| c.is_ascii_digit());
            (prefix, &value[prefix.len()..])
        };
    if !matches!(tail, "1" | "01" | "001" | "0001") {
        return None;
    }
    Some(Action::Number {
        prefix: prefix.into(),
        digits: tail.len() as u8,
    })
}

fn action(s: &str) -> Option<(&str, Action)> {
    let lower = s.to_ascii_lowercase();
    for (verb, rename) in [("move ", false), ("rename ", true)] {
        if let Some(rest) = lower.strip_prefix(verb) {
            let split = verb.len() + first_verb(rest, &[" to "])?.0;
            let name = &s[split + 4..];
            let op = if rename {
                number(name)?
            } else {
                Action::MoveTo {
                    folder: argument(name)?.into(),
                }
            };
            return Some((s[verb.len()..split].trim(), op));
        }
    }
    if let Some((i, verb)) = first_verb(s, &VERBS) {
        let dest = &s[i + verb.len()..];
        let op = if verb.contains('名') || verb == "改成" {
            number(dest)?
        } else {
            Action::MoveTo {
                folder: argument(dest)?.into(),
            }
        };
        return Some((s[..i].trim(), op));
    }
    let s = ["organize ", "group ", "sort "]
        .into_iter()
        .find_map(|w| lower.strip_prefix(w).map(|_| &s[w.len()..]))
        .unwrap_or(s);
    let lower = s.to_ascii_lowercase();
    let stem = lower
        .strip_suffix("整理")
        .or_else(|| lower.strip_suffix("归档"))
        .or_else(|| lower.strip_suffix("分类"))
        .unwrap_or(&lower);
    for (suffix, month) in [
        ("按修改月份", true),
        ("按月份", true),
        ("按月", true),
        ("by month", true),
        ("按文件类型", false),
        ("按类型", false),
        ("by type", false),
    ] {
        if let Some(source) = stem.strip_suffix(suffix) {
            let op = if month {
                Action::ByMonth {}
            } else {
                Action::ByType {}
            };
            return Some((s[..source.len()].trim(), op));
        }
    }
    None
}

fn filter(text: &str) -> Option<Filter> {
    let mut input = text.trim().to_ascii_lowercase();
    let mut name = String::new();
    if let Some((i, term)) = first_verb(
        &input,
        &["文件名包含", "名称包含", "文件名含", "name contains "],
    ) {
        let (literal, rest) = quotes(text[i + term.len()..].trim_start())?;
        name = literal.into();
        let rest = rest.trim_start();
        input = format!(
            "{} {}",
            &input[..i],
            rest.strip_prefix('的').unwrap_or(rest)
        )
        .trim()
        .to_ascii_lowercase();
    }
    // 不把“所选文件”降级成“当前列表”，也不沿用查找模式的宽松动词。
    if ["帮我找", "找出", "查找"]
        .iter()
        .any(|s| input.starts_with(s))
    {
        return None;
    }
    if matches!(
        input.as_str(),
        "所有文件" | "全部文件" | "文件" | "all files" | "files"
    ) {
        input.clear();
    } else if !input.ends_with("压缩文件") {
        for suffix in ["的文件", "文件", " files"] {
            if let Some(s) = input.strip_suffix(suffix) {
                if s.trim().is_empty() {
                    return None;
                }
                input = s.trim().into();
                break;
            }
        }
    }
    input = input
        .replace(" from last month", " last month")
        .replace(" from this month", " this month");
    let mut extension = String::new();
    let mut tokens = Vec::new();
    for term in input.split_whitespace() {
        if let Some(ext) = term.strip_prefix("*.").or_else(|| term.strip_prefix('.')) {
            if !extension.is_empty() || ext.is_empty() {
                return None;
            }
            extension = ext.into();
        } else {
            tokens.push(term);
        }
    }
    let q = Query::parse(&tokens.join(" "))?;
    if !q.name.is_empty() {
        return None;
    }
    Some(Filter {
        kind: q.kind.map(|k| k.info().label.id.into()),
        period: q.when,
        size: q.size.map(|(greater, bytes)| Size { greater, bytes }),
        name,
        extension,
    })
}

pub(super) fn parse(text: &str) -> Option<Recipe> {
    let input = text.trim();
    if input.is_empty() || input.len() > 1024 || input.chars().any(char::is_control) {
        return None;
    }
    let text = input.strip_prefix("请").unwrap_or(input).trim_start();
    let text = text.strip_prefix("帮我").unwrap_or(text).trim_start();
    let text = text.strip_prefix(['把', '将']).unwrap_or(text).trim_start();
    let (source, action) = action(text)?;
    if source.is_empty() && matches!(action, Action::MoveTo { .. } | Action::Number { .. }) {
        return None;
    }
    let rule = Recipe {
        filter: filter(source)?,
        action,
    };
    rule.validate().ok()?;
    Some(rule)
}

/// 收藏按稳定 ID 还原为可编辑的中英文命令，不把原始输入或目录历史写进设置。
pub(super) fn describe(rule: &Recipe, zh: bool) -> Option<String> {
    let f = &rule.filter;
    let mut parts = Vec::new();
    if !f.name.is_empty() {
        parts.push(if zh {
            format!("名称包含「{}」", f.name)
        } else {
            format!("name contains \"{}\"", f.name)
        });
    }
    if f.period != Period::Any {
        let (a, b) = match f.period {
            Period::Today => ("今天", "today"),
            Period::ThisMonth => ("本月", "this month"),
            Period::LastMonth => ("上个月", "last month"),
            Period::Any => unreachable!(),
        };
        parts.push(if zh { a } else { b }.to_string());
    }
    if let Some(id) = &f.kind {
        let label = &KINDS
            .into_iter()
            .find(|k| k.info().label.id == id)?
            .info()
            .label;
        parts.push(if zh { label.zh } else { label.en }.to_owned());
    }
    if !f.extension.is_empty() {
        parts.push(format!("*.{}", f.extension));
    }
    if let Some(size) = f.size {
        parts.push(size_label((size.greater, size.bytes)));
    }
    if parts.is_empty() {
        parts.push(if zh { "所有文件" } else { "all files" }.into());
    }
    let source = parts.join(" ");
    let text = match &rule.action {
        Action::ByType {} => {
            if zh {
                format!("把{source}按类型整理")
            } else {
                format!("Organize {source} by type")
            }
        }
        Action::ByMonth {} => {
            if zh {
                format!("把{source}按修改月份整理")
            } else {
                format!("Organize {source} by month")
            }
        }
        Action::MoveTo { folder } => {
            if zh {
                format!("把{source}移到「{folder}」")
            } else {
                format!("Move {source} to \"{folder}\"")
            }
        }
        Action::Number { prefix, digits } => {
            let first = format!("{:0width$}", 1, width = *digits as usize);
            if zh {
                format!("把{source}重命名为「{prefix}」{first}")
            } else {
                format!("Rename {source} to \"{prefix}\"{first}")
            }
        }
    };
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn instructions_roundtrip_across_ui_languages_without_reinterpreting_names() {
        for s in [
            "把上个月的照片移到「精选」",
            "把大于 100 MB 的视频放到『影像』",
            "把图片按修改月份归档",
            "按类型整理",
            "把 .JPG 文件按月份整理",
            "把 PDF 重命名为 合同_001",
            "把文件名包含“发票”的 PDF 移到「报销」",
            "请帮我把今天的图片移到相册",
            "Move photos from last month to \"Vacation 2026\"",
            "Rename images to Trip_01",
            "Organize files by month",
            "Rename name contains \"ROAD\" *.jpeg to \"Trip2025\"01",
            "把文件名包含「移到」的文件放入「项目」",
            "把文件名包含「旅行」的图片移到「改名为」",
            r#"Move name contains "trip to sea" images to "Travel to sea""#,
            "把图片移到「名称包含」",
            r#"Rename images to "Summer 2026"001"#,
            "把名称包含「改名为」的压缩文件移至「收藏」",
        ] {
            let rule = parse(s).unwrap_or_else(|| panic!("{s}"));
            for zh in [true, false] {
                let line = describe(&rule, zh).unwrap();
                assert_eq!(parse(&line).as_ref(), Some(&rule), "{s} → {line}");
            }
        }
    }
    #[test]
    fn every_visible_file_type_is_reusable_in_both_languages() {
        for kind in KINDS {
            let label = &kind.info().label;
            if matches!(label.id, "kind-folders" | "kind-other") {
                continue;
            }
            let rule = Recipe {
                filter: Filter {
                    kind: Some(label.id.into()),
                    period: Period::ThisMonth,
                    name: "test".into(),
                    ..Default::default()
                },
                action: Action::ByType {},
            };
            for zh in [true, false] {
                let line = describe(&rule, zh).unwrap();
                assert_eq!(parse(&line).as_ref(), Some(&rule), "{line}");
            }
        }
    }

    #[test]
    fn exact_filters_and_numbering_only() {
        let rule = parse("把上个月修改超过100MB的视频移到「片段」").unwrap();
        assert_eq!(rule.filter.kind.as_deref(), Some("kind-video"));
        assert_eq!(rule.filter.period, Period::LastMonth);
        assert_eq!(
            rule.filter.size,
            Some(Size {
                greater: true,
                bytes: 100 << 20
            })
        );
        assert_eq!(
            rule.action,
            Action::MoveTo {
                folder: "片段".into()
            }
        );
        assert_eq!(
            parse("把图片改名为 abc-001").unwrap().action,
            Action::Number {
                prefix: "abc-".into(),
                digits: 3
            }
        );
        for bad in [
            "删除所有文件",
            "把照片上传到网络",
            "不要把图片移到精选",
            "把图片移到精选然后删除原件",
            "把图片移到「x」并重命名为 a_01",
            "移到收件箱",
            "把图片移到../x",
            "把图片移到「/tmp」",
            "把照片移动到「未闭合",
            "把大于 10 的图片按月整理",
            "把文件改名为 Test_002",
            "move images to here and delete",
            "把未知类型移到草稿",
            "把上个月和今天的图片按月整理",
            "把 *.jpg *.png 移到相册",
            "把图片改名为 .hidden_01",
            "把所选文件移到精选",
            "Move selected files to here",
            "把图片移到精选并放到桌面",
            "把图片移到精选并归档到相册",
            "把查找图片移到相册",
            "把图片移到相册名称包含「海」",
            "把图片改名为「半个引号_001",
            "把文件名包含「草稿」的文件放到『未完成",
            "把照片放入文件夹按月整理",
            "把图片移到加密并复制到共享",
        ] {
            assert!(parse(bad).is_none(), "{bad}");
        }
    }
}
