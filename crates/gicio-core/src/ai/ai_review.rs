//! The AI as a reviewer: it reads (part of) the change and reports findings anchored to lines.

use super::json_extract::extract_object_with_key;
use super::numbered::numbered_diff;
use super::overview::change_overview;
use super::{instructions_prompt, ExtraInstructions};
use crate::review::{FindingSource, HunkRef, Session};
use serde::Deserialize;

const BUDGET: usize = 250_000;

pub fn build_ai_review_prompt(s: &Session, scope: &[HunkRef], focus: Option<&str>, extra: &ExtraInstructions) -> String {
    let mut out = String::from("You are a strict senior code reviewer. Review the code change below, which may have been written by an AI agent.\n");
    out.push_str(&change_overview(s));
    let diff = numbered_diff(s, scope, BUDGET);
    out.push_str(&format!(
        "\nThe part to review (columns: old line, new line, then the diff line):\n```\n{diff}```\n\
         You may read any file in the repository for context. Do not modify anything.\n"
    ));
    if let Some(f) = focus {
        out.push_str(&format!("\nThe reviewer asks you to focus on: {f}\n"));
    }
    out.push_str(&instructions_prompt(&s.state.repo, &s.state.backend.engine, extra));
    out.push_str(
        "\nReport only real problems, most important first: bugs, unhandled edge cases, swallowed or wrong error handling, \
         race conditions, security issues, dead or duplicated code, APIs that don't exist or are misused, needless \
         complexity, changes unrelated to the purpose, tests that don't test anything. A clear, worthwhile improvement \
         may be reported as \"info\". No style nitpicks a formatter would fix, no praise. If there is nothing worth \
         reporting, return an empty list.\n\
         Respond with ONLY a JSON object (all text in the reviewer's language, details at most 3 sentences):\n\
         {\"conclusions\":\"…\",\"findings\":[{\"path\":\"src/a.rs\",\"line\":12,\"endLine\":14,\"side\":\"new\",\
         \"severity\":\"error|warning|info\",\"title\":\"…\",\"detail\":\"…\",\"suggestion\":\"…\"}]}\n\
         `conclusions`: your overall verdict in at most 5 short markdown bullet points: is the change ready, the main \
         risks, what the reviewer should look at first.\n\
         `line`/`endLine` are new-file line numbers (old-file numbers with \"side\":\"old\" for removed code).\n\
         `suggestion` (optional, only with \"side\":\"new\"): the exact code that should replace lines `line`..`endLine`, \
         complete and with the file's indentation, so the reviewer can apply it with one click; an empty string deletes \
         those lines. Give it only when the fix stays within those lines and you are sure of it; leave it out otherwise.\n",
    );
    out
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawFinding {
    pub path: String,
    pub line: u32,
    pub end_line: Option<u32>,
    #[serde(default)]
    pub side: Option<String>,
    #[serde(default)]
    pub severity: Option<String>,
    pub title: String,
    #[serde(default)]
    pub detail: String,
    /// Replacement for new-file lines `line..=end_line`.
    #[serde(default)]
    pub suggestion: Option<String>,
}

/// What the AI reviewer answered: its overall verdict and what it found.
#[derive(Deserialize)]
pub struct RawAiReview {
    #[serde(default)]
    pub conclusions: String,
    pub findings: Vec<RawFinding>,
}

pub fn parse_ai_review(answer: &str) -> Option<RawAiReview> {
    serde_json::from_value(extract_object_with_key(answer, "findings")?).ok()
}

pub fn parse_findings(answer: &str) -> Option<Vec<RawFinding>> {
    parse_ai_review(answer).map(|r| r.findings)
}

/// Prompt for fixing a set of findings in the working tree.
pub fn build_fix_prompt(s: &Session, findings: &[crate::review::Finding], extra: &ExtraInstructions) -> String {
    let mut out = String::from("Fix the following problems found during code review, by editing files in the working tree.\n");
    out.push_str(&format!("Repository: {}\n\n", s.state.repo.path().display()));
    for f in findings {
        let what = if f.source == FindingSource::Intent { " (not part of the task: fix it by undoing just this change)" } else { "" };
        out.push_str(&format!("- {}:{}-{} [{:?}]{what} {}: {}\n", f.path, f.line, f.end_line, f.severity, f.title, f.detail));
    }
    out.push_str(&instructions_prompt(&s.state.repo, &s.state.backend.engine, extra));
    out.push_str(
        "\nKeep each fix minimal and focused; change nothing unrelated; never commit or change git state. If a finding is \
         wrong, leave the code alone and say so. Finish with a short list: one line per finding, what you did.\n",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_conclusions_and_the_suggested_code() {
        let r = parse_ai_review(r#"Done. {"conclusions":"- Ready","findings":[{"path":"a.rs","line":2,"title":"t","suggestion":"fn b() {}"}]}"#).unwrap();
        assert_eq!(r.conclusions, "- Ready");
        assert_eq!(r.findings[0].suggestion.as_deref(), Some("fn b() {}"));
    }

    #[test]
    fn an_answer_without_conclusions_or_suggestions_still_counts() {
        let r = parse_ai_review(r#"{"findings":[{"path":"a.rs","line":2,"title":"t"}]}"#).unwrap();
        assert_eq!((r.conclusions.as_str(), r.findings[0].suggestion.is_none()), ("", true));
    }
}
