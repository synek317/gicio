//! Hunks that only change whitespace: reindenting, rewrapping, spaces around operators.

use crate::diff::{Hunk, LineKind};

/// Languages where indentation or line breaks carry meaning, so whitespace is never "only formatting".
const LAYOUT_SENSITIVE: &[&str] = &["py", "pyi", "yml", "yaml", "mk", "coffee", "pug", "haml", "sass", "styl", "nim", "fs", "fsx", "md", "rst"];

/// True when the removed and the added lines say the same once whitespace outside string literals is
/// ignored.
pub fn is_formatting_only(h: &Hunk) -> bool {
    let ext = h.path.extension().unwrap_or("");
    let name = h.path.as_str().rsplit('/').next().unwrap_or("");
    if h.changed_lines() == 0 || LAYOUT_SENSITIVE.contains(&ext) || name == "Makefile" {
        return false;
    }
    let quotes: &[char] = if ext == "rs" { &['"', '`'] } else { &['"', '\'', '`'] };
    let side = |kind: LineKind| {
        let text: Vec<&str> = h.lines.iter().filter(|l| l.kind == kind).map(|l| l.text.as_str()).collect();
        squash(&text.join("\n"), quotes)
    };
    side(LineKind::Removed) == side(LineKind::Added)
}

/// `text` without whitespace, except inside string literals (where it matters).
fn squash(text: &str, quotes: &[char]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut open: Option<char> = None;
    let mut escaped = false;
    for c in text.chars() {
        match open {
            Some(q) => {
                out.push(c);
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == q {
                    open = None;
                }
            }
            None if quotes.contains(&c) => {
                open = Some(c);
                out.push(c);
            }
            None if c.is_whitespace() => {}
            None => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::test_hunk;
    use super::*;

    #[test]
    fn reindented_and_rewrapped_code_is_formatting() {
        let h = test_hunk("src/a.rs", &["-fn f(a: u32,b: u32) {}", "+fn f(", "+    a: u32,", "+    b: u32", "+) {}"]);
        assert!(is_formatting_only(&h));
    }

    #[test]
    fn whitespace_inside_a_string_is_a_real_change() {
        let h = test_hunk("src/a.rs", &["-let s = \"a b\";", "+let s = \"a  b\";"]);
        assert!(!is_formatting_only(&h));
    }

    #[test]
    fn a_different_token_is_a_real_change() {
        let h = test_hunk("src/a.ts", &["-let x = a + b;", "+let x = a - b;"]);
        assert!(!is_formatting_only(&h));
    }

    #[test]
    fn python_indentation_is_never_formatting() {
        let h = test_hunk("app.py", &["-    return x", "+        return x"]);
        assert!(!is_formatting_only(&h));
    }

    #[test]
    fn removed_blank_lines_are_formatting() {
        let h = test_hunk("src/a.rs", &[" fn a() {}", "-", "-", " fn b() {}"]);
        assert!(is_formatting_only(&h));
    }
}
