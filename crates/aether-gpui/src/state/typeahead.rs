//! 文件区的短期输入缓冲；目录身份、超时和失焦统一清理。
use std::time::{Duration, Instant};

pub(crate) const INPUT_TIMEOUT: Duration = Duration::from_millis(1_000);

#[derive(Default)]
pub(crate) struct Typeahead {
    prefix: String,
    last_input: Option<Instant>,
    scope: Option<(u64, u64, u64)>,
}

impl Typeahead {
    pub fn clear(&mut self) {
        self.prefix.clear();
        self.last_input = None;
        self.scope = None;
    }

    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    pub fn push(&mut self, scope: (u64, u64, u64), input: &str, now: Instant) -> bool {
        if self.scope != Some(scope)
            || self
                .last_input
                .is_none_or(|last| now.duration_since(last) > INPUT_TIMEOUT)
        {
            self.clear();
        }
        let input = input.to_lowercase();
        let cycling = input.chars().count() == 1 && self.prefix == input;
        if !cycling {
            self.prefix.push_str(&input);
        }
        self.last_input = Some(now);
        self.scope = Some(scope);
        cycling
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_second_prefix_and_repeated_letter_cycle_are_case_insensitive() {
        let mut state = Typeahead::default();
        let now = Instant::now();
        let scope = (1, 2, 3);
        assert!(!state.push(scope, "X", now));
        assert!(state.push(scope, "x", now + Duration::from_millis(100)));
        assert_eq!(state.prefix(), "x");
        assert!(!state.push(scope, "M", now + Duration::from_millis(900)));
        assert_eq!(state.prefix(), "xm");
        assert!(!state.push(scope, "a", now + Duration::from_millis(1901)));
        assert_eq!(state.prefix(), "a");
    }

    #[test]
    fn pane_tab_and_directory_changes_and_explicit_blur_reset_the_buffer() {
        let mut state = Typeahead::default();
        let now = Instant::now();
        for scope in [(1, 1, 1), (1, 2, 1), (2, 2, 1), (2, 2, 2)] {
            assert!(!state.push(scope, "x", now));
            assert_eq!(state.prefix(), "x");
        }
        state.clear();
        assert!(!state.push((2, 2, 2), "m", now));
        assert_eq!(state.prefix(), "m");
    }
}
