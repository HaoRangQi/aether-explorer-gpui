//! 只对已经过敏感路径检查的预览片段做词法着色，不再读取文件。
use crate::{theme::glass::rgb as components, views::glass::optics::contrast};
use gpui_kit::{HighlightStyle, Rgba, StyledText, rgb};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Comment,
    String,
    Keyword,
    Number,
}

fn tokens(text: &str, ext: &str) -> Vec<(Range<usize>, Token)> {
    let hash = matches!(ext, "py" | "sh" | "toml" | "yaml" | "yml");
    let slash = matches!(
        ext,
        "rs" | "ts" | "tsx" | "js" | "jsx" | "jsonc" | "swift" | "c" | "cpp" | "h" | "go" | "java"
    );
    if !hash && !slash && ext != "json" && ext != "css" {
        return Vec::new();
    }
    let mut spans = Vec::new();
    let mut cursor = text.char_indices().peekable();
    while let Some((start, c)) = cursor.next() {
        let rest = &text[start..];
        let kind = if (hash && c == '#') || (slash && rest.starts_with("//")) {
            while cursor.next_if(|(_, ch)| *ch != '\n').is_some() {}
            Token::Comment
        } else if (slash || ext == "css") && rest.starts_with("/*") {
            cursor.next();
            while let Some((_, ch)) = cursor.next() {
                if ch == '*' && cursor.next_if(|(_, ch)| *ch == '/').is_some() {
                    break;
                }
            }
            Token::Comment
        } else if matches!(c, '"' | '\'' | '\x60') {
            let mut escaped = false;
            for (_, ch) in cursor.by_ref() {
                if ch == '\n' && c != '\x60' {
                    break;
                }
                if !escaped && ch == c {
                    break;
                }
                escaped = !escaped && ch == '\\';
            }
            Token::String
        } else if c.is_ascii_digit() {
            while cursor
                .next_if(|(_, ch)| ch.is_ascii_digit() || matches!(ch, '.' | '_'))
                .is_some()
            {}
            Token::Number
        } else if c.is_alphabetic() || c == '_' {
            while cursor
                .next_if(|(_, ch)| ch.is_alphanumeric() || *ch == '_')
                .is_some()
            {}
            let word = &text[start..cursor.peek().map_or(text.len(), |x| x.0)];
            if !matches!(
                word,
                "true"
                    | "false"
                    | "null"
                    | "True"
                    | "False"
                    | "None"
                    | "let"
                    | "const"
                    | "var"
                    | "fn"
                    | "mut"
                    | "pub"
                    | "mod"
                    | "use"
                    | "struct"
                    | "type"
                    | "enum"
                    | "impl"
                    | "trait"
                    | "def"
                    | "func"
                    | "class"
                    | "function"
                    | "interface"
                    | "return"
                    | "if"
                    | "elif"
                    | "else"
                    | "for"
                    | "in"
                    | "while"
                    | "loop"
                    | "break"
                    | "continue"
                    | "match"
                    | "switch"
                    | "case"
                    | "default"
                    | "from"
                    | "import"
                    | "package"
                    | "export"
                    | "new"
                    | "async"
                    | "await"
                    | "throw"
                    | "try"
                    | "except"
                    | "catch"
                    | "as"
                    | "static"
                    | "void"
                    | "int"
                    | "public"
                    | "private"
                    | "self"
                    | "this"
            ) {
                continue;
            }
            Token::Keyword
        } else {
            continue;
        };
        let end = cursor.peek().map_or(text.len(), |x| x.0);
        spans.push((start..end, kind));
    }
    spans
}

// 黑白主题的三个强调色可能相同。按预览底色选取可读的语义色，不改全局主题。
fn palette(background: Rgba) -> [Rgba; 4] {
    let bg = components(background);
    [
        (0x6333a0, 0xd9b4ff),
        (0x914000, 0xffc08a),
        (0x00604c, 0x80e3bc),
        (0x515e70, 0xb6c6dc),
    ]
    .map(|(dark, light)| {
        let dark = rgb(dark);
        let light = rgb(light);
        let ratio = |color| contrast(bg, components(color));
        let best = if ratio(dark) >= ratio(light) {
            dark
        } else {
            light
        };
        if ratio(best) >= 4.5 {
            best
        } else if ratio(rgb(0)) > ratio(rgb(0xffffff)) {
            rgb(0)
        } else {
            rgb(0xffffff)
        }
    })
}

pub(super) fn highlight(text: String, extension: &str, background: Rgba) -> StyledText {
    let spans = tokens(&text, extension);
    if spans.is_empty() {
        return StyledText::new(text);
    }
    let [keyword, number, string, comment] = palette(background);
    StyledText::new(text).with_highlights(spans.into_iter().map(|(range, token)| {
        let tint = match token {
            Token::Keyword => keyword,
            Token::Number => number,
            Token::String => string,
            Token::Comment => comment,
        };
        (
            range,
            HighlightStyle {
                color: Some(tint.into()),
                ..Default::default()
            },
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syntax_colors_are_distinct_on_neutral_themes_and_readable_on_custom_panels() {
        for bg in [0xe9e9e9, 0x242424, 0x777777, 0x506b90] {
            let colors = palette(rgb(bg));
            for (i, c) in colors.iter().enumerate() {
                assert!(contrast(components(*c), components(rgb(bg))) >= 4.5);
                if matches!(bg, 0xe9e9e9 | 0x242424) {
                    assert!(!colors[..i].contains(c));
                }
            }
        }
    }

    #[test]
    fn strings_keep_utf8_and_comment_markers_intact() {
        let src = "let 名字 = \"🌊 // \\\"\"; // 2\ntrue 12.5 /* 甲";
        let parts = tokens(src, "rs")
            .into_iter()
            .map(|(range, kind)| (&src[range], kind))
            .collect::<Vec<_>>();
        assert_eq!(
            parts,
            [
                ("let", Token::Keyword),
                ("\"🌊 // \\\"\"", Token::String),
                ("// 2", Token::Comment),
                ("true", Token::Keyword),
                ("12.5", Token::Number),
                ("/* 甲", Token::Comment)
            ]
        );
        assert!(tokens(src, "txt").is_empty());
        assert_eq!(tokens("x=1 # '", "py").last().unwrap().1, Token::Comment);
        assert_eq!(tokens("{\"键\": false}", "json").len(), 2);
    }
}
