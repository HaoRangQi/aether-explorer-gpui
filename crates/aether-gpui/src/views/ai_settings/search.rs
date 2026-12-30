//! 只用当前面板已经读到的元数据，不访问模型或递归扫描磁盘。
use super::{
    Scope,
    organize::{Mode, Source},
    review::{leaf, muted, row},
    *,
};
use crate::{
    i18n::tr,
    state::{
        categories::{self, Kind},
        projection::format_size,
    },
    ui_test::probe,
    views::icon,
};
use aether_core::FileKind;
use chrono::{Datelike, Local, NaiveDate};
use gpui_kit_material::prelude::*;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum Period {
    #[default]
    Any,
    Today,
    ThisMonth,
    LastMonth,
}

impl Period {
    fn matches(self, day: NaiveDate, today: NaiveDate) -> bool {
        match self {
            Self::Any => true,
            Self::Today => day == today,
            Self::ThisMonth => day.year() == today.year() && day.month() == today.month(),
            Self::LastMonth => today
                .with_day(1)
                .and_then(|d| d.pred_opt())
                .is_some_and(|d| d.month() == day.month() && d.year() == day.year()),
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Query {
    kind: Option<Kind>,
    when: Period,
    size: Option<(bool, u64)>,
    name: String,
}

const UNITS: [(&str, u64); 4] = [("GB", 1 << 30), ("MB", 1 << 20), ("KB", 1 << 10), ("B", 1)];

fn separator(c: char) -> bool {
    c.is_whitespace() || matches!(c, '、' | '，' | ',')
}

// 只移除独立的条件词。保留 Cover.jpg、我的照片.pdf 等文件名中的关键字。
fn take_term(input: &mut String, term: &str) -> bool {
    if term.is_empty() {
        return false;
    }
    for (start, _) in input.match_indices(term) {
        let end = start + term.len();
        if (start == 0 || input[..start].ends_with(separator))
            && (end == input.len()
                || input[end..].starts_with(separator)
                || input[end..].starts_with(['>', '<']))
        {
            input.replace_range(start..end, " ");
            return true;
        }
    }
    false
}

fn take_date(input: &mut String, term: &str) -> bool {
    if take_term(input, term) {
        return true;
    }
    // 中文和日语的日期、修改动作与类型之间通常没有空格。
    if !matches!(
        term,
        "上个月" | "上月" | "本月" | "这个月" | "今天" | "先月" | "今月" | "今日"
    ) {
        return false;
    }
    let Some(after) = input.strip_prefix(term) else {
        return false;
    };
    let after = after
        .strip_prefix("修改过")
        .or_else(|| after.strip_prefix("修改"))
        .unwrap_or(after);
    let remaining = after.strip_prefix(['的', 'の']).unwrap_or(after);
    if remaining.len() == input.len() - term.len()
        || remaining
            .split_whitespace()
            .next()
            .is_some_and(|s| s.contains('.'))
    {
        return false;
    }
    *input = remaining.to_owned();
    true
}

fn size_label((greater, limit): (bool, u64)) -> String {
    // 文件行显示近似值；查找条件必须保留精确的字节数，才能反复编辑。
    let (unit, scale) = UNITS
        .into_iter()
        .find(|(_, scale)| limit >= *scale && limit.is_multiple_of(*scale))
        .unwrap_or(("B", 1));
    format!(
        "{} {} {unit}",
        if greater { ">" } else { "<" },
        limit / scale
    )
}

fn extract_period(rest: &mut String) -> Period {
    for (term, when) in [
        ("du mois dernier", Period::LastMonth),
        ("за прошлый месяц", Period::LastMonth),
        ("지난달", Period::LastMonth),
        ("上个月", Period::LastMonth),
        ("上月", Period::LastMonth),
        ("先月", Period::LastMonth),
        ("本月", Period::ThisMonth),
        ("这个月", Period::ThisMonth),
        ("今天", Period::Today),
        ("last month", Period::LastMonth),
        ("this month", Period::ThisMonth),
        ("today", Period::Today),
        (&tr("上个月").to_lowercase(), Period::LastMonth),
        (&tr("本月").to_lowercase(), Period::ThisMonth),
        (&tr("今天").to_lowercase(), Period::Today),
    ] {
        if take_date(rest, term) {
            for action in ["modified", "修改过", "修改"] {
                take_term(rest, action);
            }
            return when;
        }
    }

    Period::Any
}

fn extract_kind(rest: &mut String) -> Option<Kind> {
    for kind in categories::KINDS {
        if matches!(kind, Kind::Folders | Kind::Other) {
            continue;
        }
        let label = &kind.info().label;
        if take_term(rest, label.zh)
            || take_term(rest, &label.en.to_lowercase())
            || take_term(rest, &tr(label.zh).to_lowercase())
        {
            return Some(kind);
        }
    }
    for (term, kind) in [
        ("vidéos", Kind::Video),
        ("видео", Kind::Video),
        ("動画", Kind::Video),
        ("동영상", Kind::Video),
        ("影片", Kind::Video),
        ("照片", Kind::Images),
        ("音乐", Kind::Audio),
        ("文档", Kind::Documents),
        ("压缩包", Kind::Archives),
        ("pdf", Kind::Pdf),
        ("videos", Kind::Video),
        ("photos", Kind::Images),
        ("documents", Kind::Documents),
    ] {
        if take_term(rest, term) {
            return Some(kind);
        }
    }

    None
}

impl Query {
    pub(super) fn parse(text: &str) -> Option<Self> {
        let original = text.trim().to_lowercase();
        let mut rest = ["帮我找", "找出", "查找"]
            .into_iter()
            .find_map(|word| original.strip_prefix(word))
            .unwrap_or(&original)
            .trim_start()
            .to_owned();
        let when = extract_period(&mut rest);
        let mut size = None;
        for (term, greater) in [
            (">", true),
            ("<", false),
            ("超过", true),
            ("大于", true),
            ("小于", false),
            ("不到", false),
            ("over", true),
            ("under", false),
        ] {
            let Some((pos, _)) = rest.match_indices(term).find(|(i, _)| {
                matches!(term, ">" | "<")
                    || ((*i == 0 || rest[..*i].ends_with(separator))
                        && rest[*i + term.len()..]
                            .trim_start()
                            .starts_with(|c: char| c.is_ascii_digit()))
            }) else {
                continue;
            };
            let end = rest[pos + term.len()..].trim_start();
            let n = end.bytes().take_while(u8::is_ascii_digit).count();
            let amount: u64 = end[..n].parse().ok()?;
            let end = end[n..].trim_start();
            let (unit, scale) = UNITS.into_iter().find(|(unit, _)| {
                end.get(..unit.len())
                    .is_some_and(|s| s.eq_ignore_ascii_case(unit))
            })?;
            let tail = &end[unit.len()..];
            if !tail.is_empty() && !tail.starts_with(separator) && !tail.starts_with('的') {
                return None;
            }
            size = Some((greater, amount.checked_mul(scale)?));
            let tail = tail.trim_start();
            rest = format!(
                "{} {}",
                &rest[..pos],
                tail.strip_prefix('的').unwrap_or(tail)
            );
            break;
        }
        if rest.contains(['>', '<']) {
            return None;
        }

        let kind = extract_kind(&mut rest);
        let name = if kind.is_some() || size.is_some() || when != Period::Any {
            rest.trim_matches(separator).to_owned()
        } else {
            original
        };
        Some(Self {
            when,
            size,
            kind,
            name,
        })
    }

    fn filters(&self) -> [(String, bool); 3] {
        let kind = tr(self.kind.unwrap_or(Kind::Images).info().label.zh);
        let when = tr(match self.when {
            Period::Any | Period::LastMonth => "上个月",
            Period::ThisMonth => "本月",
            Period::Today => "今天",
        });
        let size = size_label(self.size.unwrap_or((true, 100 << 20)));
        [
            (kind, self.kind.is_some()),
            (when, self.when != Period::Any),
            (size, self.size.is_some()),
        ]
    }

    fn toggle(&self, index: usize) -> String {
        let mut terms = self
            .filters()
            .into_iter()
            .enumerate()
            .filter_map(|(i, (term, active))| (active != (i == index)).then_some(term))
            .collect::<Vec<_>>();
        if !self.name.is_empty() {
            terms.push(self.name.clone());
        }
        terms.join(" ")
    }

    pub(super) fn matches(&self, file: &aether_core::FileEntry, today: NaiveDate) -> bool {
        if !file.capabilities.rename
            || file.kind != FileKind::File
            || file.is_symlink
            || self.kind.is_some_and(|k| categories::classify(file) != k)
            || self.size.is_some_and(|(greater, limit)| {
                !file
                    .size_bytes
                    .is_some_and(|n| if greater { n > limit } else { n < limit })
            })
            || (!self.name.is_empty() && !file.display_name.to_lowercase().contains(&self.name))
        {
            return false;
        }
        self.when == Period::Any
            || file
                .modified
                .and_then(|t| i64::try_from(t.0).ok())
                .is_some_and(|ns| {
                    self.when.matches(
                        chrono::DateTime::from_timestamp_nanos(ns)
                            .with_timezone(&Local)
                            .date_naive(),
                        today,
                    )
                })
    }
}

#[derive(Default)]
pub(super) struct Search {
    query: Option<Query>,
    hits: Vec<(Source, Option<u64>)>,
    offset: usize,
}
const PAGE: usize = 4;
const MAX_RESULTS: usize = 5_000;
impl Search {
    pub(super) fn can_organize(&self) -> bool {
        self.query.as_ref().is_some_and(|q| q != &Query::default())
            && (1..=MAX_RESULTS).contains(&self.hits.len())
    }
}

impl Explorer {
    pub(crate) fn search_changed(&mut self, cx: &mut Context<Self>) {
        if self.dialog == Some(Dialog::AI) && self.ai_settings.scope == Scope::Folders {
            self.folder_query_changed(cx);
            return;
        }
        if self.dialog != Some(Dialog::AI) || self.ai_settings.scope != Scope::Find {
            return;
        }
        let text = self.input("smart-query", cx);
        self.ai_settings.search.query = Query::parse(&text);
        self.filter_search(cx);
    }

    fn filter_search(&mut self, cx: &mut Context<Self>) {
        let today = Local::now().date_naive();
        let pane = self.tab().pane();
        let mut hits = Vec::new();
        if let Some(q) = &self.ai_settings.search.query
            && q != &Query::default()
            && self.organize_root().is_some()
            && !self.tab().home
            && Some(&pane.location) == self.dialog_location.as_ref()
        {
            hits = pane
                .projected
                .indices
                .iter()
                .filter_map(|i| pane.entries.get(*i))
                .filter(|e| q.matches(e, today))
                .take(MAX_RESULTS + 1)
                .map(|e| (self.organize_source(e), e.size_bytes))
                .collect();
        }
        self.ai_settings.search.hits = hits;
        self.ai_settings.search.offset = 0;
        cx.notify();
    }

    pub(super) fn discard_stale_search_scope(&mut self, cx: &App) {
        let state = &self.ai_settings.organizer;
        if !state.from_search {
            return;
        }
        let search = &self.ai_settings.search;
        // 同一分类、同一数量的命中也可能是另一批文件，不能沿用旧范围。
        if search.query != Query::parse(&self.input("smart-query", cx))
            || Some(&self.tab().pane().location) != self.dialog_location.as_ref()
            || self.tab().home
            || !search
                .hits
                .iter()
                .map(|(file, _)| &file.path)
                .eq(state.sources.iter().map(|file| &file.path))
        {
            self.ai_settings.organizer.sources.clear();
        }
    }

    pub(crate) fn organize_search(&mut self, cx: &mut Context<Self>) {
        // 不因切换目录或尚未送达的输入事件，直接接受界面上没审阅过的结果。
        if Some(&self.tab().pane().location) != self.dialog_location.as_ref()
            || self.tab().home
            || self.ai_settings.search.query != Query::parse(&self.input("smart-query", cx))
        {
            self.search_changed(cx);
            return;
        }
        if !self.ai_settings.search.can_organize() {
            return;
        }
        self.dialog_selection.clear();
        let organizer = &mut self.ai_settings.organizer;
        organizer.sources = self
            .ai_settings
            .search
            .hits
            .iter()
            .map(|(file, _)| file.clone())
            .collect();
        organizer.from_search = true;
        organizer.mode = Mode::Sort;
        self.switch_ai_scope(Scope::Organize, cx);
    }

    pub(super) fn render_search(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.ai_settings.search;
        let count = state.hits.len();
        let mut body = div().flex().flex_col().gap_2();
        if self.organize_root().is_none() || self.tab().home {
            return muted()
                .py_4()
                .child(tr("请打开本地目录再查找文件。"))
                .into_any_element();
        }
        body = body.child(probe(
            "smart-query",
            TextField::new("smart-query", &self.form["smart-query"])
                .label(tr("在当前列表中查找文件"))
                .placeholder(tr("上个月修改、超过 100 MB 的视频"))
                .outlined()
                .density(TextFieldDensity::Compact)
                .w_full(),
        ));
        let Some(q) = &state.query else {
            return body
                .child(muted().child(tr("请用 > 100 MB 或 < 1 GB 表示大小。")))
                .into_any_element();
        };
        let mut filters = row().flex_wrap();
        for (i, (value, active)) in q.filters().into_iter().enumerate() {
            filters = filters.child(probe(
                ("find-filter", i),
                MaterialButton::new(("find-filter", i))
                    .variant(if active {
                        ButtonVariant::Tonal
                    } else {
                        ButtonVariant::Outlined
                    })
                    .button_size(ButtonSize::Small)
                    .aria_selected(active)
                    .labeled(value)
                    .child(icon(if active { "close" } else { "add" }).size(px(16.)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(q) = &this.ai_settings.search.query {
                            let text = q.toggle(i);
                            this.form["smart-query"]
                                .update(cx, |input, cx| input.set_value(text, window, cx));
                            this.search_changed(cx);
                        }
                    })),
            ));
        }
        body = body.child(filters);
        if q == &Query::default() {
            return body
                .child(
                    muted()
                        .py_3()
                        .child(tr("按名称、类型、修改日期或大小查找，仅在本机处理。")),
                )
                .into_any_element();
        }
        if !q.name.is_empty() {
            body = body.child(
                muted()
                    .truncate()
                    .child(format!("{} · {}", tr("名称"), q.name)),
            );
        }
        if count == 0 || count > MAX_RESULTS {
            return body
                .child(muted().py_3().child(tr(if count == 0 {
                    "没有匹配的文件"
                } else {
                    "匹配结果超过 5,000 项，请缩小查找范围。"
                })))
                .into_any_element();
        }
        let mut nav = row()
            .child(muted().child(format!(
                "{}–{} / {count}",
                state.offset + 1,
                (state.offset + PAGE).min(count)
            )))
            .child(div().flex_1());
        for (id, offset, symbol, label) in [
            (
                "find-prev",
                state.offset.saturating_sub(PAGE),
                "chevron_left",
                "上一页",
            ),
            ("find-next", state.offset + PAGE, "chevron_right", "下一页"),
        ] {
            nav = nav.child(
                IconButton::new(id, icon(symbol), tr(label))
                    .button_size(ButtonSize::ExtraSmall)
                    .disabled(offset == state.offset || offset >= count)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ai_settings.search.offset = offset;
                        cx.notify();
                    })),
            );
        }
        body.child(
            div()
                .rounded(px(16.))
                .px_4()
                .py_2()
                .bg(color(ColorRole::SURFACE_CONTAINER_LOW))
                .children(
                    state
                        .hits
                        .iter()
                        .skip(state.offset)
                        .take(PAGE)
                        .map(|(file, size)| {
                            row()
                                .h(px(36.))
                                .child(icon(file.symbol).size(px(18.)))
                                .child(div().min_w_0().truncate().flex_1().child(leaf(&file.path)))
                                .child(muted().child(format_size(*size)))
                        }),
                ),
        )
        .child(nav)
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[::core::prelude::v1::test]
    fn query_understands_calendar_month_and_strict_sizes() {
        let query = Query::parse("上个月修改、超过 100 MB 的视频").unwrap();
        assert_eq!(
            query,
            Query {
                kind: Some(Kind::Video),
                when: Period::LastMonth,
                size: Some((true, 100 << 20)),
                name: String::new()
            }
        );
        for text in [
            "帮我找上个月修改超过100MB的视频",
            "Videos modified last month over 100 MB",
            "Vidéos du mois dernier > 100 MB",
            "Видео за прошлый месяц > 100 MB",
            "先月の動画 > 100 MB",
            "지난달 동영상 > 100 MB",
        ] {
            assert_eq!(query, Query::parse(text).unwrap(), "{text}");
        }
        let day = |y, m, d| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert!(query.when.matches(day(2025, 12, 31), day(2026, 1, 1)));
        assert!(query.when.matches(day(2024, 2, 29), day(2024, 3, 31)));
        assert!(!query.when.matches(day(2026, 1, 1), day(2026, 1, 15)));
        assert!(!query.when.matches(day(2024, 12, 31), day(2026, 1, 1)));
        assert!(Period::ThisMonth.matches(day(2026, 1, 1), day(2026, 1, 31)));
        assert!(!Period::Today.matches(day(2026, 1, 1), day(2026, 1, 2)));
        for text in [
            "大于 20",
            ">18446744073709551615 GB",
            "< -1 KB",
            "> 1 MBps",
            "<1 MB >1 KB",
            ">=1 GB",
        ] {
            assert!(Query::parse(text).is_none(), "{text}");
        }
        assert_eq!(
            Query::parse("小于 2 KB 的图片").unwrap().size,
            Some((false, 2048))
        );
    }

    #[::core::prelude::v1::test]
    fn names_are_not_fragmented_into_conditions() {
        for name in [
            "Cover.jpg",
            "over the moon.mp3",
            "查找方法.pdf",
            "thunder.docx",
            "Video.mp4",
            "last month.pdf",
            "我的照片.pdf",
            "今天的照片.jpg",
            "新的资料",
            "照片集",
        ] {
            assert_eq!(
                Query::parse(name).unwrap(),
                Query {
                    name: name.to_lowercase(),
                    ..Default::default()
                }
            );
        }
        assert_eq!(Query::parse("图片 我的照片").unwrap().name, "我的照片");
    }

    #[::core::prelude::v1::test]
    fn chips_round_trip_without_rounding_the_size_or_losing_filters() {
        let original = Query::parse("上个月修改、超过 1025 KB 的视频").unwrap();
        let with_size = Query::parse(&original.toggle(0)).unwrap();
        assert_eq!(with_size.size, Some((true, 1025 * 1024)));
        assert_eq!(with_size.kind, None);
        assert_eq!(with_size.when, Period::LastMonth);
        let only_size = Query::parse(&with_size.toggle(1)).unwrap();
        assert_eq!(only_size.when, Period::Any);
        assert_eq!(only_size.toggle(2), "");
        let images = Query::parse(&Query::default().toggle(0)).unwrap();
        assert_eq!(images.kind, Some(Kind::Images));
        let named = Query::parse(&Query::parse("我的照片.jpg").unwrap().toggle(2)).unwrap();
        assert_eq!(named.name, "我的照片.jpg");
        assert_eq!(named.size, Some((true, 100 << 20)));
    }

    #[::core::prelude::v1::test]
    fn only_eligible_files_meeting_strict_size_and_name_are_included() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("Cover.jpg");
        std::fs::write(&path, b"image").unwrap();
        let mut entry = aether_core::FileEntry::from_path(&path).unwrap();
        let day = Local::now().date_naive();
        for (text, expected) in [
            ("图片 Cover.jpg >4 B", true),
            ("图片 <6 B", true),
            ("图片 <5 B", false),
            ("图片 >5 B", false),
            ("视频", false),
            ("Cover.jpg", true),
            ("other.jpg", false),
        ] {
            assert_eq!(
                Query::parse(text).unwrap().matches(&entry, day),
                expected,
                "{text}"
            );
        }
        entry.size_bytes = None;
        assert!(!Query::parse("< 1 KB").unwrap().matches(&entry, day));
        entry.modified = None;
        assert!(!Query::parse("今天").unwrap().matches(&entry, day));
        let images = Query::parse("图片").unwrap();
        entry.is_symlink = true;
        assert!(!images.matches(&entry, day));
        entry.is_symlink = false;
        entry.capabilities.rename = false;
        assert!(!images.matches(&entry, day));
        assert!(!images.matches(
            &aether_core::FileEntry::from_path(root.path()).unwrap(),
            day
        ));
    }

    #[::core::prelude::v1::test]
    fn only_nonempty_reviewable_sets_can_transfer() {
        let mut state = Search {
            query: Query::parse("图片"),
            ..Default::default()
        };
        assert!(!state.can_organize());
        let hit = (
            Source {
                path: "file.jpg".into(),
                symbol: "image",
                regular: true,
                category: None,
            },
            None,
        );
        state.hits.resize(MAX_RESULTS, hit.clone());
        assert!(state.can_organize());
        state.hits.push(hit);
        assert!(!state.can_organize());
        state.hits.truncate(1);
        assert!(state.can_organize());
        for text in ["   ", "<"] {
            state.query = Query::parse(text);
            assert!(!state.can_organize());
        }
    }
}
