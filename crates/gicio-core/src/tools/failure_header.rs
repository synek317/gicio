use regex::Regex;
use std::sync::LazyLock;

/// Lines that open a failure or a diagnostic: `error[E0308]: …`, `warning: …`, `Failed Ns.Test`,
/// `FAIL src/a.test.ts`, `--- FAIL: TestX`, `---- tests::x stdout ----`, `thread 'x' panicked`,
/// `● suite › test`, `✖ test`, `____ test_x ____`.
static HEADER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:error|warning)(?:\[[^\]]*\])?:|fail(?:ed)?\b|-{3,4} \S|thread '.*' panicked|[●✕✖×✗✘❌]|_{3,} \S.* _{3,}$)").unwrap()
});

/// Whether `line` opens a failure or a diagnostic whose location may come a few lines later.
pub fn is_failure_header(line: &str) -> bool {
    HEADER.is_match(line.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_usual_headers() {
        for line in [
            "error[E0425]: cannot find value `x` in this scope",
            "warning: unused variable: `y`",
            "  Failed Ns.FooTests.Adds [3 ms]",
            " FAIL  src/sum.test.ts > sum > adds",
            "--- FAIL: TestSum (0.00s)",
            "---- tests::adds stdout ----",
            "thread 'tests::adds' panicked at src/lib.rs:10:9:",
            "  ● sum › adds",
            "✖ adds (0.6ms)",
            "_________________________ test_x _________________________",
        ] {
            assert!(is_failure_header(line), "{line}");
        }
    }

    #[test]
    fn leaves_other_lines_alone() {
        for line in ["test tests::adds ... FAILED", "-----------", "   Compiling gicio v0.1.0", "assertion `left == right` failed", "errors: 0"] {
            assert!(!is_failure_header(line), "{line}");
        }
    }
}
