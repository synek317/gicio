//! Codex picks the id of a new session itself and prints it in the header it writes to stderr.

use super::AiSessionId;

/// The id in Codex's `session id: …` header line.
pub fn parse_codex_session_line(line: &str) -> Option<AiSessionId> {
    AiSessionId::new(line.trim().strip_prefix("session id:")?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_header_line() {
        let id = parse_codex_session_line("session id: 01a23029-5445-70d0-8ab2-15e37f3ad80f").unwrap();
        assert_eq!(id.as_str(), "01a23029-5445-70d0-8ab2-15e37f3ad80f");
    }

    #[test]
    fn ignores_other_lines() {
        assert!(parse_codex_session_line("model: gpt-5").is_none());
        assert!(parse_codex_session_line("the session id: is not here").is_none());
        assert!(parse_codex_session_line("session id:").is_none());
    }
}
