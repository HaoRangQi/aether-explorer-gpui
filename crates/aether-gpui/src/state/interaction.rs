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
        .find(|index| names[*index].to_lowercase().starts_with(&prefix))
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
}
