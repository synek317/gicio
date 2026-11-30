//! The reviewer's verdict on a request, sent with the forge's API: approve it, ask for changes, or
//! only comment. GitHub has all three as kinds of review. GitLab's REST API can approve, but has no
//! "request changes" (only its web page has), so there it withdraws the reviewer's approval and
//! posts the comment.

use super::super::comments::cli;
use super::super::{Forge, PullRequestUrl};
use super::{api_path, VerdictNote};
use crate::domain::CommitId;
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Approve,
    RequestChanges,
    Comment,
}

impl Verdict {
    /// Asking for changes or only commenting says nothing without a comment.
    pub fn needs_note(self) -> bool {
        self != Self::Approve
    }
}

/// One call to the forge's API.
#[derive(Debug, PartialEq)]
enum Call {
    Post { path: String, body: Value },
    /// A call that fails when there is nothing to undo (GitLab answers 404 to withdrawing an
    /// approval that was never given): that failure is fine.
    PostUnlessAbsent { path: String },
}

/// Sends the verdict on the request at commit `head` (the commit that was reviewed); returns what
/// happened, for the reviewer.
pub fn submit(pr: &PullRequestUrl, verdict: Verdict, note: Option<&VerdictNote>, head: &CommitId) -> Result<String> {
    for call in calls(pr, verdict, note, head)? {
        match call {
            Call::Post { path, body } => post_retrying(pr, &path, &body)?,
            Call::PostUnlessAbsent { path } => match cli::post::<Value>(pr, &path, &json!({})) {
                Err(e) if e.to_string().contains("404") => {}
                other => {
                    other?;
                }
            },
        }
    }
    Ok(done(pr, verdict))
}

/// Right after a push the forge may not know the new commit yet and refuses to approve it (GitLab
/// answers 409 when `sha` is not the request's latest commit): try again a few times.
fn post_retrying(pr: &PullRequestUrl, path: &str, body: &Value) -> Result<()> {
    let mut tries = 0;
    loop {
        match cli::post::<Value>(pr, path, body) {
            Err(e) if tries < 4 && e.to_string().contains("409") => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            other => return other.map(|_| ()),
        }
    }
}

fn calls(pr: &PullRequestUrl, verdict: Verdict, note: Option<&VerdictNote>, head: &CommitId) -> Result<Vec<Call>> {
    if verdict.needs_note() && note.is_none() {
        bail!("write a comment to go with it");
    }
    let request = api_path::request(pr);
    Ok(match pr.forge() {
        Forge::GitHub => {
            let event = match verdict {
                Verdict::Approve => "APPROVE",
                Verdict::RequestChanges => "REQUEST_CHANGES",
                Verdict::Comment => "COMMENT",
            };
            let mut body = json!({ "event": event, "commit_id": head.as_str() });
            if let Some(n) = note {
                body["body"] = json!(n.as_str());
            }
            vec![Call::Post { path: format!("{request}/reviews"), body }]
        }
        Forge::GitLab => {
            let comment = note.map(|n| Call::Post { path: format!("{request}/notes"), body: json!({ "body": n.as_str() }) });
            let mut out = match verdict {
                Verdict::Approve => vec![Call::Post { path: format!("{request}/approve"), body: json!({ "sha": head.as_str() }) }],
                Verdict::RequestChanges => vec![Call::PostUnlessAbsent { path: format!("{request}/unapprove") }],
                Verdict::Comment => vec![],
            };
            out.extend(comment);
            out
        }
    })
}

fn done(pr: &PullRequestUrl, verdict: Verdict) -> String {
    let label = pr.label();
    match (verdict, pr.forge()) {
        (Verdict::Approve, _) => format!("Approved {label}"),
        (Verdict::RequestChanges, Forge::GitHub) => format!("Requested changes on {label}"),
        (Verdict::RequestChanges, Forge::GitLab) => format!("Withdrew your approval of {label} and posted your comment"),
        (Verdict::Comment, _) => format!("Commented on {label}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head() -> CommitId {
        CommitId::new(&"a".repeat(40)).unwrap()
    }

    fn note() -> VerdictNote {
        VerdictNote::new("Please rename it").unwrap()
    }

    #[test]
    fn github_sends_one_review_tied_to_the_reviewed_commit() {
        let pr = PullRequestUrl::parse("https://github.com/o/r/pull/3").unwrap();
        let got = calls(&pr, Verdict::RequestChanges, Some(&note()), &head()).unwrap();
        assert_eq!(got, vec![Call::Post { path: "repos/o/r/pulls/3/reviews".into(), body: json!({ "event": "REQUEST_CHANGES", "commit_id": head().as_str(), "body": "Please rename it" }) }]);
        let got = calls(&pr, Verdict::Approve, None, &head()).unwrap();
        assert_eq!(got, vec![Call::Post { path: "repos/o/r/pulls/3/reviews".into(), body: json!({ "event": "APPROVE", "commit_id": head().as_str() }) }]);
    }

    #[test]
    fn gitlab_approves_the_reviewed_commit_and_comments_separately() {
        let pr = PullRequestUrl::parse("https://gitlab.com/g/p/-/merge_requests/4").unwrap();
        let got = calls(&pr, Verdict::Approve, Some(&note()), &head()).unwrap();
        assert_eq!(
            got,
            vec![
                Call::Post { path: "projects/g%2Fp/merge_requests/4/approve".into(), body: json!({ "sha": head().as_str() }) },
                Call::Post { path: "projects/g%2Fp/merge_requests/4/notes".into(), body: json!({ "body": "Please rename it" }) },
            ]
        );
    }

    #[test]
    fn gitlab_request_changes_withdraws_the_approval() {
        let pr = PullRequestUrl::parse("https://gitlab.com/g/p/-/merge_requests/4").unwrap();
        let got = calls(&pr, Verdict::RequestChanges, Some(&note()), &head()).unwrap();
        assert_eq!(got[0], Call::PostUnlessAbsent { path: "projects/g%2Fp/merge_requests/4/unapprove".into() });
        assert_eq!(got.len(), 2);
        assert_eq!(calls(&pr, Verdict::Comment, Some(&note()), &head()).unwrap().len(), 1);
    }

    #[test]
    fn only_approving_goes_without_a_comment() {
        let pr = PullRequestUrl::parse("https://github.com/o/r/pull/3").unwrap();
        assert!(calls(&pr, Verdict::RequestChanges, None, &head()).is_err());
        assert!(calls(&pr, Verdict::Comment, None, &head()).is_err());
    }
}
