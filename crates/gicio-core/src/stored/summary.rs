//! What a kept review says about itself, read without opening it (no diff, no git): enough to name
//! it and to tell how far it got.

use crate::domain::Timestamp;
use crate::pull_request::PullRequestInfo;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct ReviewSummary {
    /// `HEAD` for uncommitted changes, else the branch or commit the review starts from.
    pub base_ref: Option<String>,
    pub pull_request: Option<PullRequestInfo>,
    pub progress: Option<ReviewProgress>,
    /// Missing in reviews kept before it was recorded.
    pub created_at: Option<Timestamp>,
    /// The last save; missing like `created_at`.
    pub updated_at: Option<Timestamp>,
    pub discussions: usize,
}

/// Lines marked (accepted or deferred) out of the changed lines at the last save. Approximate: the
/// change may have moved on since.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewProgress {
    pub marked: usize,
    pub total: usize,
}

impl ReviewProgress {
    pub fn finished(&self) -> bool {
        self.total > 0 && self.marked >= self.total
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    #[serde(default)]
    base_ref: Option<String>,
    #[serde(default)]
    marks: Vec<IgnoredAny>,
    #[serde(default)]
    line_signature: Vec<IgnoredAny>,
    #[serde(default)]
    pull_request: Option<PullRequestInfo>,
    #[serde(default)]
    created_at: Option<Timestamp>,
    #[serde(default)]
    updated_at: Option<Timestamp>,
    #[serde(default, alias = "threads")]
    discussions: Vec<IgnoredAny>,
}

impl ReviewSummary {
    /// Empty when the file cannot be read (it is still listed, and can still be deleted).
    pub fn read(file: &Path) -> Self {
        std::fs::read(file).ok().and_then(|b| Self::parse(&b)).unwrap_or_default()
    }

    fn parse(json: &[u8]) -> Option<Self> {
        let s: Stored = serde_json::from_slice(json).ok()?;
        let total = s.line_signature.len();
        let progress = (total > 0).then(|| ReviewProgress { marked: s.marks.len().min(total), total });
        Some(Self { base_ref: s.base_ref, pull_request: s.pull_request, progress, created_at: s.created_at, updated_at: s.updated_at, discussions: s.discussions.len() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_marks_against_changed_lines() {
        let s = ReviewSummary::parse(br#"{"baseRef":"main","marks":[{"x":1},{"x":2}],"lineSignature":[1,2,3],"other":true}"#).unwrap();
        assert_eq!(s.base_ref.as_deref(), Some("main"));
        assert_eq!(s.progress, Some(ReviewProgress { marked: 2, total: 3 }));
        assert!(!s.progress.unwrap().finished());
        let done = ReviewSummary::parse(br#"{"marks":[1,2,3,4],"lineSignature":[1,2,3]}"#).unwrap();
        assert!(done.progress.unwrap().finished());
        assert!(ReviewSummary::parse(br#"{"marks":[]}"#).unwrap().progress.is_none());
        assert!(ReviewSummary::parse(b"not json").is_none());
    }

    #[test]
    fn knows_when_it_was_started_and_saved() {
        let s = ReviewSummary::parse(br#"{"createdAt":1700000000000,"updatedAt":1700000500000,"discussions":[{},{}]}"#).unwrap();
        assert_eq!((s.created_at.map(|t| t.millis()), s.updated_at.map(|t| t.millis()), s.discussions), (Some(1_700_000_000_000), Some(1_700_000_500_000), 2));
        // Saved before they were called discussions.
        assert_eq!(ReviewSummary::parse(br#"{"threads":[{}]}"#).unwrap().discussions, 1);
        let old = ReviewSummary::parse(b"{}").unwrap();
        assert!(old.created_at.is_none() && old.updated_at.is_none());
    }

    #[test]
    fn knows_the_request() {
        let s = ReviewSummary::parse(br#"{"pullRequest":{"url":"https://github.com/o/r/pull/3","title":"Fix"}}"#).unwrap();
        let pr = s.pull_request.unwrap();
        assert_eq!(pr.url.to_string(), "https://github.com/o/r/pull/3");
        assert_eq!(pr.title.as_deref(), Some("Fix"));
    }
}
