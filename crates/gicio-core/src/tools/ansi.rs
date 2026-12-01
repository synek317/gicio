use regex::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

static ESCAPE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)").unwrap());

/// Text without terminal colours and links, for tools that colour their output whatever they are told.
pub fn strip_ansi(text: &str) -> Cow<'_, str> {
    ESCAPE.replace_all(text, "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_colours_and_links() {
        assert_eq!(strip_ansi("\x1b[31mFAIL\x1b[0m src/a.ts:3:1"), "FAIL src/a.ts:3:1");
        assert_eq!(strip_ansi("\x1b]8;;file:///a\x07a.rs\x1b]8;;\x07"), "a.rs");
        assert_eq!(strip_ansi("plain"), "plain");
    }
}
