/// Lines kept from what a failed program printed.
const TAIL_LINES: usize = 30;
/// Longer lines are cut, so one huge JSON line can't fill the journal.
const MAX_LINE: usize = 2000;

/// The end of what a failed program printed: its error output, or its standard output when it
/// wrote its errors there.
pub(super) fn shown_lines(out: &std::process::Output) -> Vec<String> {
    tail_lines(if out.stderr.iter().all(u8::is_ascii_whitespace) { &out.stdout } else { &out.stderr })
}

/// The last non-empty lines of a program's output.
pub(super) fn tail_lines(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(TAIL_LINES)..].iter().map(|l| cut(l)).collect()
}

pub(super) fn cut(line: &str) -> String {
    if line.chars().count() <= MAX_LINE {
        return line.to_string();
    }
    format!("{}…", line.chars().take(MAX_LINE).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_non_empty_lines() {
        let text: String = (1..=40).map(|n| format!("line {n}\n\n")).collect();
        let got = tail_lines(text.as_bytes());
        assert_eq!(got.len(), 30);
        assert_eq!(got.first().unwrap(), "line 11");
        assert_eq!(got.last().unwrap(), "line 40");
    }

    #[test]
    fn cuts_very_long_lines() {
        assert_eq!(cut(&"y".repeat(2500)).chars().count(), 2001);
        assert_eq!(cut("short"), "short");
    }
}
