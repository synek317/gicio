use regex::Regex;
use std::sync::LazyLock;

/// A file name with an extension, as programs print it: relative, absolute, or a Windows path.
const PATH: &str = r#"(?:file://)?((?:[A-Za-z]:)?[^\s:()\[\]'"<>,|=]+\.[A-Za-z][A-Za-z0-9]{0,9})"#;

/// `a.rs:12`, `a.rs:12:5` (compilers, linters, panics, pytest, go) and `a.cs:line 12` (.NET stack traces).
static COLON: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"{PATH}(?::line (\d+)|:(\d+)(?::\d+)?)")).unwrap());
/// `a.cs(12,5)`, `a.cs(12,5,14,2)` (MSBuild, tsc).
static PARENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"{PATH}\((\d+)(?:,\d+)?(?:,(\d+),\d+)?\)")).unwrap());
/// `File "a.py", line 12` (Python tracebacks).
static PYTHON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"File "([^"]+)", line (\d+)"#).unwrap());

/// Where a line of a program's output points: a file, as printed, and lines in it.
#[derive(Debug, PartialEq, Eq)]
pub struct OutputLocation<'a> {
    pub path: &'a str,
    pub line: u32,
    pub end_line: u32,
    /// Where the location is in the output line, in bytes.
    pub start: usize,
    pub end: usize,
    /// A stack frame form, which never carries the message itself.
    pub frame: bool,
}

impl<'a> OutputLocation<'a> {
    /// The first location in `text`, if any.
    pub fn find(text: &'a str) -> Option<Self> {
        [Self::colon(text), Self::parens(text), Self::python(text)].into_iter().flatten().min_by_key(|l| l.start)
    }

    fn colon(text: &'a str) -> Option<Self> {
        let c = COLON.captures(text)?;
        let (line, frame) = match (c.get(2), c.get(3)) {
            (Some(l), _) => (l, true),
            (None, Some(l)) => (l, false),
            _ => return None,
        };
        Self::new(&c, line.as_str(), None, frame)
    }

    fn parens(text: &'a str) -> Option<Self> {
        let c = PARENS.captures(text)?;
        Self::new(&c, &c[2], c.get(3).map(|m| m.as_str()), false)
    }

    fn python(text: &'a str) -> Option<Self> {
        let c = PYTHON.captures(text)?;
        Self::new(&c, &c[2], None, true)
    }

    fn new(c: &regex::Captures<'a>, line: &str, end: Option<&str>, frame: bool) -> Option<Self> {
        let whole = c.get(0)?;
        let line = line.parse::<u32>().ok()?.max(1);
        let end_line = end.and_then(|e| e.parse().ok()).unwrap_or(line).max(line);
        Some(Self { path: c.get(1)?.as_str(), line, end_line, start: whole.start(), end: whole.end(), frame })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> (&str, u32, u32, bool) {
        let l = OutputLocation::find(text).unwrap();
        (l.path, l.line, l.end_line, l.frame)
    }

    #[test]
    fn reads_compiler_and_linter_locations() {
        assert_eq!(at("  --> src/main.rs:4:5"), ("src/main.rs", 4, 4, false));
        assert_eq!(at("app/a.py:1:8: F401 [*] `os` imported but unused"), ("app/a.py", 1, 1, false));
        assert_eq!(at("src/a.ts(3,7): error TS2322: Type 'string'"), ("src/a.ts", 3, 3, false));
        assert_eq!(at(r"C:\repo\B.cs(3,1,5,2): error CA1822: x"), (r"C:\repo\B.cs", 3, 5, false));
    }

    #[test]
    fn reads_test_failure_locations() {
        assert_eq!(at("thread 'tests::adds' panicked at src/lib.rs:10:9:"), ("src/lib.rs", 10, 10, false));
        assert_eq!(at("      at Object.toBe (src/sum.test.ts:5:15)"), ("src/sum.test.ts", 5, 5, false));
        assert_eq!(at("   at Ns.FooTests.Adds() in /repo/tests/FooTests.cs:line 12"), ("/repo/tests/FooTests.cs", 12, 12, true));
        assert_eq!(at(r#"  File "/repo/tests/test_a.py", line 7, in test_x"#), ("/repo/tests/test_a.py", 7, 7, true));
        assert_eq!(at("    sum_test.go:12: expected 3, got 4"), ("sum_test.go", 12, 12, false));
        assert_eq!(at("file:///repo/a.js:2:1"), ("/repo/a.js", 2, 2, false));
    }

    #[test]
    fn ignores_lines_without_a_file_and_line() {
        for text in ["test result: ok. 3 passed", "Running unittests src/lib.rs (target/debug/deps/x)", "at 12:30:45", "FAILED tests/test_a.py::test_x - assert 1 == 2", "version 1.2.3:4"] {
            assert_eq!(OutputLocation::find(text), None, "{text}");
        }
    }

    #[test]
    fn says_where_the_location_is() {
        let l = OutputLocation::find("x src/a.rs:3:1: boom").unwrap();
        assert_eq!((l.start, l.end), (2, 14));
    }
}
