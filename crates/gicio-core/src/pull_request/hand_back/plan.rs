use super::{BranchName, RequestTitle, ReviewNote};
use crate::domain::CommitMessage;
use serde::Deserialize;

/// How the reviewer wraps up the request's review, as confirmed in the app.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HandBack {
    /// Approve the reviewed commit; changes in the review copy stay there.
    Approve {
        #[serde(default, deserialize_with = "blank_is_none")]
        note: Option<ReviewNote>,
    },
    /// The review copy's changes as suggestions on the request's lines.
    Suggest {
        #[serde(default, deserialize_with = "blank_is_none")]
        note: Option<ReviewNote>,
    },
    /// The review copy's changes committed on a new branch, with a request of their own into the
    /// reviewed one, assigned to its author.
    NewRequest { message: CommitMessage, branch: BranchName, title: RequestTitle },
}

fn blank_is_none<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<ReviewNote>, D::Error> {
    let raw: Option<String> = Option::deserialize(d)?;
    Ok(ReviewNote::optional(raw.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_app_sends() {
        let p: HandBack = serde_json::from_str(r#"{"kind":"newRequest","message":"Fix","branch":"review/pr-1","title":"Fixes"}"#).unwrap();
        assert!(matches!(p, HandBack::NewRequest { ref branch, .. } if branch.as_str() == "review/pr-1"));
        assert!(matches!(serde_json::from_str(r#"{"kind":"approve","note":"  "}"#).unwrap(), HandBack::Approve { note: None }));
        assert!(matches!(serde_json::from_str(r#"{"kind":"suggest"}"#).unwrap(), HandBack::Suggest { note: None }));
        assert!(serde_json::from_str::<HandBack>(r#"{"kind":"newRequest","message":"Fix","branch":"a b","title":"x"}"#).is_err());
        assert!(serde_json::from_str::<HandBack>(r#"{"kind":"requestChanges"}"#).is_err());
    }
}
