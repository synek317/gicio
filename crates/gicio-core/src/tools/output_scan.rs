use super::failure_header::is_failure_header;
use super::output_location::OutputLocation;
use super::output_place::OutputPlace;
use super::ToolDiagnostic;
use crate::domain::FilePath;
use std::collections::HashSet;

/// How far above a stack frame its failure's header may be.
const HEADER_REACH: usize = 30;
const MAX_DETAIL_LINES: usize = 40;
const MAX_TITLE: usize = 200;

/// What a program's output says about the change.
#[derive(Debug, Default)]
pub struct ScannedOutput {
    /// Problems located in changed files.
    pub found: Vec<ToolDiagnostic>,
    /// How many other places of the repository the output points at.
    pub outside: usize,
}

/// Reads the locations in a program's output (compiler and linter messages, failed tests, stack
/// traces). A line with a message after its location is a problem of its own; a bare location
/// (a stack frame, rustc's `-->`) belongs to the failure above it, which gets only its first
/// location in the change.
pub fn scan_output(text: &str, place: impl Fn(&str) -> OutputPlace) -> ScannedOutput {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = ScannedOutput::default();
    let mut seen: HashSet<(FilePath, u32)> = HashSet::new();
    let mut outside: HashSet<(String, u32)> = HashSet::new();
    let mut blocks: HashSet<usize> = HashSet::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(loc) = OutputLocation::find(line) else { continue };
        let path = match place(loc.path) {
            OutputPlace::InChange(p) => p,
            OutputPlace::Outside => {
                outside.insert((loc.path.to_string(), loc.line));
                continue;
            }
            OutputPlace::Unknown => continue,
        };
        if seen.contains(&(path.clone(), loc.line)) {
            continue;
        }
        let problem = match message(&lines, i, &loc) {
            Some(title) => Problem { title, detail: following(&lines, i) },
            None => {
                let header = header_of(&lines, i);
                let block = header.unwrap_or_else(|| paragraph_start(&lines, i));
                if !blocks.insert(block) {
                    continue;
                }
                let start = block.min(i);
                Problem { title: frame_title(&lines, i, &loc, header), detail: lines[start..=paragraph_end(&lines, block.max(i))].join("\n") }
            }
        };
        seen.insert((path.clone(), loc.line));
        out.found.push(problem.into_diagnostic(path, loc.line, loc.end_line));
    }
    out.outside = outside.len();
    out
}

struct Problem {
    title: String,
    detail: String,
}

impl Problem {
    fn into_diagnostic(self, path: FilePath, line: u32, end_line: u32) -> ToolDiagnostic {
        let level = if self.title.to_lowercase().contains("warning") { "warning" } else { "error" };
        let detail: Vec<&str> = self.detail.lines().take(MAX_DETAIL_LINES).collect();
        ToolDiagnostic { path, line, end_line, level: level.to_string(), title: shorten(&self.title), detail: detail.join("\n") }
    }
}

/// The message on the location's line (`a.py:3: F401 …`), or on the next one when the line ends
/// with the location and a colon (a Rust panic).
fn message(lines: &[&str], i: usize, loc: &OutputLocation) -> Option<String> {
    if loc.frame {
        return None;
    }
    let after = &lines[i][loc.end..];
    let said = after.trim_start_matches([':', '-', ')', ',', ' ', '\t']).trim();
    if meaningful(said) {
        return Some(said.to_string());
    }
    let next = lines.get(i + 1).map(|l| l.trim()).filter(|l| meaningful(l) && OutputLocation::find(l).is_none())?;
    if after.trim() != ":" {
        return None;
    }
    let before = before_location(lines[i], loc);
    Some(if meaningful(&before) { format!("{before}: {next}") } else { next.to_string() })
}

/// Text, not punctuation or a number.
fn meaningful(s: &str) -> bool {
    s.chars().filter(|c| c.is_alphabetic()).count() >= 3
}

/// The line before its location, without the words that lead into it (`panicked at`, `in`, `-->`).
fn before_location(line: &str, loc: &OutputLocation) -> String {
    let mut s = line[..loc.start].trim().trim_end_matches(['(', ',', ':', '-', '>', ' ']).trim_end();
    for lead in [" at", " in"] {
        s = s.strip_suffix(lead).unwrap_or(s);
    }
    s.trim().to_string()
}

/// The failure a bare location belongs to: the header right below it (`node --test` prints
/// `test at a.js:4:1` first), else the nearest one at or above it.
fn header_of(lines: &[&str], i: usize) -> Option<usize> {
    if lines.get(i + 1).is_some_and(|l| is_failure_header(l)) {
        return Some(i + 1);
    }
    (i.saturating_sub(HEADER_REACH)..=i).rev().find(|&j| is_failure_header(lines[j]))
}

fn frame_title(lines: &[&str], i: usize, loc: &OutputLocation, header: Option<usize>) -> String {
    match header {
        Some(h) if h == i => before_location(lines[i], loc),
        Some(h) => lines[h].trim().to_string(),
        None => (paragraph_start(lines, i)..i).rev().map(|j| lines[j].trim()).find(|l| meaningful(l) && OutputLocation::find(l).is_none()).map(str::to_string).unwrap_or_else(|| {
            let before = before_location(lines[i], loc);
            if meaningful(&before) { before } else { format!("Problem at {}:{}", loc.path, loc.line) }
        }),
    }
}

/// The location's line and what follows it, up to a blank line, another location or another failure.
fn following(lines: &[&str], i: usize) -> String {
    let rest = lines[i + 1..].iter().take_while(|l| !l.trim().is_empty() && OutputLocation::find(l).is_none() && !is_failure_header(l));
    std::iter::once(&lines[i]).chain(rest).take(MAX_DETAIL_LINES).copied().collect::<Vec<_>>().join("\n")
}

fn paragraph_start(lines: &[&str], i: usize) -> usize {
    (0..i).rev().take_while(|&j| !lines[j].trim().is_empty()).last().unwrap_or(i)
}

fn paragraph_end(lines: &[&str], i: usize) -> usize {
    (i + 1..lines.len()).take_while(|&j| !lines[j].trim().is_empty()).last().unwrap_or(i)
}

fn shorten(title: &str) -> String {
    if title.chars().count() <= MAX_TITLE {
        return title.to_string();
    }
    format!("{}…", title.chars().take(MAX_TITLE).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Files under `src/` and `tests/` are changed, `lib/` is the rest of the repository.
    fn scan(text: &str) -> ScannedOutput {
        scan_output(text, |p| {
            let p = p.trim_start_matches("/repo/");
            if p.starts_with("src/") || p.starts_with("tests/") {
                OutputPlace::InChange(FilePath::new(p).unwrap())
            } else if p.starts_with("lib/") {
                OutputPlace::Outside
            } else {
                OutputPlace::Unknown
            }
        })
    }

    fn found(text: &str) -> Vec<(String, u32, String, String)> {
        scan(text).found.into_iter().map(|d| (d.path.to_string(), d.line, d.level, d.title)).collect()
    }

    fn one(path: &str, line: u32, level: &str, title: &str) -> (String, u32, String, String) {
        (path.into(), line, level.into(), title.into())
    }

    #[test]
    fn reads_a_cargo_test_panic() {
        let out = "running 2 tests\ntest tests::adds ... FAILED\n\nfailures:\n\n---- tests::adds stdout ----\n\nthread 'tests::adds' panicked at src/lib.rs:10:9:\nassertion `left == right` failed\n  left: 4\n right: 3\nnote: run with `RUST_BACKTRACE=1`\n\nfailures:\n    tests::adds\n";
        let s = scan(out);
        assert_eq!(found(out), [one("src/lib.rs", 10, "error", "thread 'tests::adds' panicked: assertion `left == right` failed")]);
        assert!(s.found[0].detail.contains("left: 4"), "{}", s.found[0].detail);
    }

    #[test]
    fn reads_rustc_errors_under_their_header() {
        let out = "error[E0425]: cannot find value `x` in this scope\n --> src/main.rs:4:5\n  |\n4 |     x\n  |     ^ not found\n\nwarning: unused variable: `y`\n --> src/main.rs:2:9\n  |\n";
        assert_eq!(found(out), [one("src/main.rs", 4, "error", "error[E0425]: cannot find value `x` in this scope"), one("src/main.rs", 2, "warning", "warning: unused variable: `y`")]);
    }

    #[test]
    fn reads_a_dotnet_test_failure() {
        let out = "  Failed Ns.FooTests.Adds [3 ms]\n  Error Message:\n   Assert.Equal() Failure\n  Stack Trace:\n     at Ns.Calc.Add() in /repo/src/Calc.cs:line 8\n     at Ns.FooTests.Adds() in /repo/tests/FooTests.cs:line 12\n   at System.RuntimeMethodHandle.InvokeMethod()\n\nFailed!  - Failed: 1, Passed: 2\n";
        let s = scan(out);
        assert_eq!(found(out), [one("src/Calc.cs", 8, "error", "Failed Ns.FooTests.Adds [3 ms]")]);
        assert!(s.found[0].detail.contains("Assert.Equal() Failure"));
    }

    #[test]
    fn reads_a_jest_failure_spread_over_paragraphs() {
        let out = "  ● sum › adds\n\n    expect(received).toBe(expected)\n\n    Expected: 3\n    Received: 4\n\n      at Object.toBe (src/sum.test.ts:5:15)\n      at node_modules/jest/run.js:10:3\n";
        let s = scan(out);
        assert_eq!(found(out), [one("src/sum.test.ts", 5, "error", "● sum › adds")]);
        assert!(s.found[0].detail.contains("Received: 4"));
    }

    #[test]
    fn reads_one_line_messages_each_on_its_own() {
        let out = "src/a.py:1:8: F401 [*] `os` imported but unused\nsrc/a.py:3:1: E302 expected 2 blank lines\nlib/b.py:1:1: F401 unused\nFound 3 errors.\n";
        let s = scan(out);
        assert_eq!(found(out), [one("src/a.py", 1, "error", "F401 [*] `os` imported but unused"), one("src/a.py", 3, "error", "E302 expected 2 blank lines")]);
        assert_eq!(s.outside, 1);
    }

    #[test]
    fn reads_a_node_test_failure_named_below_its_location() {
        let out = "✖ failing tests:\n\ntest at src/sum.test.js:4:1\n✖ adds (0.6ms)\n  AssertionError [ERR_ASSERTION]: Expected values to be strictly equal:\n  \n  4 !== 3\n  \n      at TestContext.<anonymous> (/repo/src/sum.test.js:4:29)\n";
        let s = scan(out);
        assert_eq!(found(out), [one("src/sum.test.js", 4, "error", "✖ adds (0.6ms)")]);
        assert!(s.found[0].detail.starts_with("test at src/sum.test.js:4:1\n✖ adds"), "{}", s.found[0].detail);
    }

    #[test]
    fn reads_pytest_tsc_and_go() {
        assert_eq!(found("/repo/tests/test_a.py:5: assert 3 == 4\n"), [one("tests/test_a.py", 5, "error", "assert 3 == 4")]);
        assert_eq!(found("src/a.ts(3,7): error TS2322: Type 'string' is not assignable\n"), [one("src/a.ts", 3, "error", "error TS2322: Type 'string' is not assignable")]);
        assert_eq!(found("--- FAIL: TestSum (0.00s)\n    src/sum_test.go:12: expected 3, got 4\n"), [one("src/sum_test.go", 12, "error", "expected 3, got 4")]);
    }

    #[test]
    fn reads_a_python_traceback() {
        let out = "_____ test_x _____\nTraceback (most recent call last):\n  File \"/repo/tests/test_a.py\", line 7, in test_x\n    assert add(1, 2) == 4\nAssertionError\n";
        assert_eq!(found(out), [one("tests/test_a.py", 7, "error", "_____ test_x _____")]);
    }

    #[test]
    fn reports_each_place_once() {
        let out = "src/a.rs:3: boom\nsrc/a.rs:3: boom again\n";
        assert_eq!(found(out).len(), 1);
    }

    #[test]
    fn finds_nothing_in_a_passing_run() {
        let s = scan("running 3 tests\ntest a ... ok\n\ntest result: ok. 3 passed; 0 failed\n");
        assert!(s.found.is_empty());
        assert_eq!(s.outside, 0);
    }
}
