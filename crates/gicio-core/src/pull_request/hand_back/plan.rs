use super::{BranchName, RequestTitle, Verdict, VerdictNote};
use crate::domain::CommitMessage;
use serde::Deserialize;

/// What the reviewer confirmed: either part may be left out.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandBack {
    #[serde(default)]
    pub changes: Option<ChangesPlan>,
    #[serde(default)]
    pub verdict: Option<VerdictPlan>,
}

/// Where the review copy's changes go, committed under `message`.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ChangesPlan {
    /// Onto the request's own branch.
    PushToSource { message: CommitMessage },
    /// Onto a new branch, with a request of its own into the reviewed one.
    #[serde(rename_all = "camelCase")]
    NewRequest { message: CommitMessage, branch: BranchName, title: RequestTitle },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerdictPlan {
    pub verdict: Verdict,
    #[serde(default, deserialize_with = "blank_is_none")]
    pub note: Option<VerdictNote>,
}

fn blank_is_none<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<VerdictNote>, D::Error> {
    let raw: Option<String> = Option::deserialize(d)?;
    Ok(VerdictNote::optional(raw.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_app_sends() {
        let p: HandBack = serde_json::from_str(r#"{"changes":{"kind":"newRequest","message":"Fix","branch":"review/pr-1","title":"Fixes"},"verdict":{"verdict":"requestChanges","note":"  "}}"#).unwrap();
        assert!(matches!(p.changes, Some(ChangesPlan::NewRequest { ref branch, .. }) if branch.as_str() == "review/pr-1"));
        let v = p.verdict.unwrap();
        assert_eq!(v.verdict, Verdict::RequestChanges);
        assert!(v.note.is_none());
        let p: HandBack = serde_json::from_str(r#"{"changes":{"kind":"pushToSource","message":"Fix"}}"#).unwrap();
        assert!(p.verdict.is_none());
        assert!(serde_json::from_str::<HandBack>(r#"{"changes":{"kind":"newRequest","message":"Fix","branch":"a b","title":"x"}}"#).is_err());
    }
}
