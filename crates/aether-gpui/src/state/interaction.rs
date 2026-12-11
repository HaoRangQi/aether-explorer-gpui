#[cfg(test)]
pub use super::filename_match::{typeahead_index, typeahead_matches};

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

    #[test]
    fn original_prefix_wins_over_pinyin_and_cycling_still_visits_both() {
        let names = ["项目说明.md", "xm-notes.md"];
        assert_eq!(typeahead_index(&names, None, "xm", false), Some(1));
        assert_eq!(typeahead_index(&names, Some(1), "xm", true), Some(0));
    }

    #[test]
    fn polyphonic_names_accept_each_reading_and_umlaut_input() {
        for query in ["chongqing", "zhongqing", "cqbg", "zqbg"] {
            assert!(typeahead_matches("重庆报告.md", query), "{query}");
        }
        for query in ["lvreport", "lüreport", "LÜReport"] {
            assert!(typeahead_matches("吕Report.md", query), "{query}");
        }
    }

    #[test]
    fn mixed_names_only_match_word_starts_and_keep_extension_literal() {
        for query in ["2026xmaether", "xm", "aether", "xiangmuaether"] {
            assert!(
                typeahead_matches("2026_项目Aether说明.md", query),
                "{query}"
            );
        }
        assert!(typeahead_matches("alphaReport.md", "report"));
        assert!(typeahead_matches("file.txt", "file.txt"));
        assert!(!typeahead_matches("alphabet.txt", "pha"));
        assert!(!typeahead_matches("项目说明.md", "iang"));
        assert!(!typeahead_matches("file.txt", "txt"));
        assert!(!typeahead_matches("file.txt", "filetxt"));
        assert!(!typeahead_matches("file.txt", ""));
        assert_eq!(typeahead_index(&[], None, "a", false), None);
    }
}
