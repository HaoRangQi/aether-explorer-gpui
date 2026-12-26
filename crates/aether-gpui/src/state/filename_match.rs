//! 文件名派生键只随目录快照生成，多音字按查询位置推进，不展开读音组合。
use pinyin::ToPinyinMulti;

#[derive(Clone, Debug)]
enum Token {
    Literal(char),
    Pinyin(Vec<String>),
}

#[derive(Clone, Debug)]
pub(crate) struct NameKey {
    folded: String,
    tokens: Vec<Token>,
    word_starts: Vec<(usize, usize)>,
    has_pinyin: bool,
}

fn fold(value: &str) -> String {
    value.to_lowercase().replace('ü', "v")
}

impl NameKey {
    pub(crate) fn new(name: &str) -> Self {
        let mut key = Self {
            folded: String::new(),
            tokens: Vec::new(),
            word_starts: Vec::new(),
            has_pinyin: false,
        };
        let mut previous_kind = 0;
        let mut previous_lowercase = false;
        // 最后一个点后的扩展名可随原文前缀输入，不单独成为定位入口。
        let extension = name.rfind('.').filter(|index| *index > 0);
        for (byte, character) in name.char_indices() {
            let pinyin = character.to_pinyin_multi();
            let kind = if pinyin.is_some() {
                3
            } else if character.is_ascii_alphabetic() {
                1
            } else if character.is_numeric() {
                2
            } else if character.is_alphanumeric() {
                4
            } else {
                0
            };
            if kind != 0
                && extension.is_none_or(|start| byte < start)
                && (kind != previous_kind || (previous_lowercase && character.is_uppercase()))
            {
                key.word_starts.push((key.folded.len(), key.tokens.len()));
            }
            let folded = fold(&character.to_string());
            key.folded.push_str(&folded);
            if let Some(readings) = pinyin {
                key.has_pinyin = true;
                let mut forms = Vec::new();
                for reading in readings {
                    let form = fold(reading.plain());
                    if !forms.contains(&form) {
                        forms.push(form);
                    }
                }
                key.tokens.push(Token::Pinyin(forms));
            } else if kind != 0 || character == '.' {
                key.tokens.extend(folded.chars().map(Token::Literal));
            }
            previous_kind = kind;
            previous_lowercase = character.is_lowercase();
        }
        key
    }

    pub(crate) fn suggestion_rank(&self, folded_query: &str) -> Option<u8> {
        if self.folded == folded_query {
            Some(0)
        } else if self.folded.contains(folded_query) || self.rank(folded_query).is_some() {
            Some(1)
        } else {
            None
        }
    }

    fn rank(&self, query: &str) -> Option<u8> {
        if self.folded.starts_with(query) {
            return Some(0);
        }
        if self.has_pinyin {
            if self.matches_from(0, query, false) {
                return Some(1);
            }
            if self.matches_from(0, query, true) {
                return Some(2);
            }
        }
        self.word_starts
            .iter()
            .filter(|&&(byte, _)| byte != 0)
            .find_map(|&(byte, token)| {
                (self.folded[byte..].starts_with(query)
                    || (self.has_pinyin
                        && (self.matches_from(token, query, false)
                            || self.matches_from(token, query, true))))
                .then_some(3)
            })
    }

    fn matches_from(&self, start: usize, query: &str, initials: bool) -> bool {
        let mut offsets = vec![0];
        let mut next = Vec::new();
        for token in &self.tokens[start..] {
            next.clear();
            for &offset in &offsets {
                let remaining = &query[offset..];
                let mut advance = |form: &str| {
                    if form.starts_with(remaining) {
                        return true;
                    }
                    if remaining.starts_with(form) {
                        let offset = offset + form.len();
                        if !next.contains(&offset) {
                            next.push(offset);
                        }
                    }
                    false
                };
                let matched = match token {
                    Token::Literal(character) => advance(character.encode_utf8(&mut [0; 4])),
                    Token::Pinyin(forms) => forms.iter().any(|form| {
                        let end = form.chars().next().map_or(0, char::len_utf8);
                        advance(if initials { &form[..end] } else { form })
                    }),
                };
                if matched {
                    return true;
                }
            }
            if next.is_empty() {
                return false;
            }
            std::mem::swap(&mut offsets, &mut next);
        }
        false
    }
}

pub(crate) fn choose_index<'a>(
    count: usize,
    current: Option<usize>,
    query: &str,
    cycling: bool,
    mut key: impl FnMut(usize) -> Option<&'a NameKey>,
) -> Option<usize> {
    if count == 0 || query.is_empty() {
        return None;
    }
    let query = fold(query);
    let start = if cycling {
        current
            .filter(|index| *index < count)
            .map_or(0, |index| (index + 1) % count)
    } else {
        0
    };
    let mut best = None;
    for offset in 0..count {
        let index = (start + offset) % count;
        if let Some(rank) = key(index).and_then(|key| key.rank(&query)) {
            if cycling || rank == 0 {
                return Some(index);
            }
            if best.is_none_or(|(previous, _)| rank < previous) {
                best = Some((rank, index));
            }
        }
    }
    best.map(|(_, index)| index)
}

#[cfg(test)]
pub fn typeahead_index(
    names: &[&str],
    current: Option<usize>,
    prefix: &str,
    cycling: bool,
) -> Option<usize> {
    let keys = names
        .iter()
        .map(|name| NameKey::new(name))
        .collect::<Vec<_>>();
    choose_index(keys.len(), current, prefix, cycling, |index| {
        Some(&keys[index])
    })
}

pub fn typeahead_matches(name: &str, query: &str) -> bool {
    !query.is_empty() && NameKey::new(name).rank(&fold(query)).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_polyphonic_characters_have_bounded_matching_state() {
        let key = NameKey::new(&"重".repeat(80));
        assert_eq!(key.tokens.len(), 80);
        assert!(key.rank(&"chong".repeat(80)).is_some());
        assert!(key.rank(&"zhong".repeat(80)).is_some());
        assert!(key.rank(&format!("{}x", "chong".repeat(79))).is_none());
    }

    #[test]
    fn exact_full_initial_and_word_prefixes_have_stable_priority() {
        let names = ["2026_项目说明", "项目说明", "新名说明", "xm-notes"];
        assert_eq!(typeahead_index(&names, None, "xm", false), Some(3));
        assert_eq!(typeahead_index(&names[..3], None, "xm", false), Some(1));
        assert_eq!(typeahead_index(&names[..1], None, "xm", false), Some(0));
        assert!(typeahead_matches("_Report.txt", "report"));
        assert_eq!(
            typeahead_index(&["Alpha", "项目"], Some(usize::MAX), "a", true),
            Some(0)
        );
    }

    #[test]
    fn original_unicode_and_unknown_letters_remain_literal() {
        assert!(typeahead_matches("𰻞说明.md", "𰻞"));
        assert!(typeahead_matches("Éclair_说明.md", "éclair"));
        assert!(typeahead_matches("项目说明.md", "项目"));
        assert!(typeahead_matches(".项目说明.md", "xm"));
        assert!(!typeahead_matches("项目说明.md", "md"));
        assert!(!typeahead_matches("file.Report", "report"));
    }
}
