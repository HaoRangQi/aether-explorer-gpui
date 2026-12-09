#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropIntent {
    Copy,
    Move,
    Ask,
}
/// Explicit modifier keys win over the cross-window preference. An ordinary
/// local drag moves; Finder's native outward drag continues to advertise Copy.
pub fn drop_intent(
    cross_window: bool,
    preference: &str,
    alt: bool,
    command: bool,
    shift: bool,
) -> DropIntent {
    if alt {
        DropIntent::Copy
    } else if shift {
        DropIntent::Move
    } else {
        let default = if cross_window {
            match preference {
                "move" => DropIntent::Move,
                "ask" => DropIntent::Ask,
                _ => DropIntent::Copy,
            }
        } else {
            DropIntent::Move
        };
        if command {
            match default {
                DropIntent::Move => DropIntent::Copy,
                _ => DropIntent::Move,
            }
        } else {
            default
        }
    }
}

pub fn typeahead_index(
    names: &[&str],
    current: Option<usize>,
    prefix: &str,
    cycling: bool,
) -> Option<usize> {
    let prefix = prefix.to_lowercase();
    let start = if cycling {
        current.map_or(0, |index| index + 1)
    } else {
        0
    };
    (0..names.len())
        .map(|offset| (start + offset) % names.len())
        .find(|index| typeahead_matches(names[*index], &prefix))
}

fn pinyin_forms(name: &str) -> (String, String) {
    use pinyin::ToPinyin;
    let mut full = String::new();
    let mut initials = String::new();
    for character in name.chars() {
        if let Some(pinyin) = character.to_pinyin() {
            let plain = pinyin.plain();
            full.push_str(plain);
            if let Some(initial) = plain.chars().next() {
                initials.push(initial);
            }
        } else {
            let lower = character.to_lowercase().collect::<String>();
            full.push_str(&lower);
            if character.is_alphanumeric() {
                initials.push_str(&lower);
            }
        }
    }
    (full, initials)
}

pub fn typeahead_matches(name: &str, query: &str) -> bool {
    let name_lower = name.to_lowercase();
    let query_lower = query.to_lowercase();
    if query_lower.is_empty() {
        return false;
    }
    if name_lower.starts_with(&query_lower)
        || (query_lower.chars().count() > 1 && name_lower.contains(&query_lower))
    {
        return true;
    }
    let (full, initials) = pinyin_forms(name);
    full.starts_with(&query_lower)
        || (query_lower.chars().count() > 1 && full.contains(&query_lower))
        || initials.starts_with(&query_lower)
        || (query_lower.chars().count() > 1 && initials.contains(&query_lower))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_drop_modifiers_override_cross_window_preference() {
        assert_eq!(
            drop_intent(true, "ask", true, false, false),
            DropIntent::Copy
        );
        assert_eq!(
            drop_intent(true, "copy", false, true, false),
            DropIntent::Move
        );
        assert_eq!(
            drop_intent(true, "move", false, true, false),
            DropIntent::Copy
        );
        assert_eq!(
            drop_intent(true, "ask", false, false, false),
            DropIntent::Ask
        );
        assert_eq!(
            drop_intent(false, "copy", false, false, false),
            DropIntent::Move
        );
        assert_eq!(
            drop_intent(false, "copy", false, true, false),
            DropIntent::Copy
        );
        assert_eq!(
            drop_intent(true, "copy", false, false, true),
            DropIntent::Move
        );
    }
    #[test]
    fn repeated_character_cycles_and_wraps() {
        let names = ["alpha", "apricot", "beta"];
        assert_eq!(typeahead_index(&names, None, "a", false), Some(0));
        assert_eq!(typeahead_index(&names, Some(0), "a", true), Some(1));
        assert_eq!(typeahead_index(&names, Some(1), "a", true), Some(0));
        assert_eq!(typeahead_index(&names, Some(0), "ap", false), Some(1));
    }

    #[test]
    fn typeahead_matches_chinese_pinyin_initials_and_mixed_names() {
        assert!(typeahead_matches("项目报告.md", "xiangmu"));
        assert!(typeahead_matches("项目报告.md", "xm"));
        assert!(typeahead_matches("项目Report.md", "xm"));
        assert!(typeahead_matches("项目Report.md", "report"));
        assert!(!typeahead_matches("项目报告.md", "zz"));
    }
}
