//! Approving the request at the commit that was reviewed, with the reviewer's comment if any.
//! GitHub takes both as one review; GitLab approves and gets the comment as a note.

use super::super::comments::cli;
use super::super::{Forge, PullRequestUrl};
use super::{api_path, ReviewNote};
use crate::domain::CommitId;
use anyhow::Result;
use serde_json::{json, Value};

pub fn approve(pr: &PullRequestUrl, note: Option<&ReviewNote>, head: &CommitId) -> Result<String> {
    for (path, body) in calls(pr, note, head) {
        cli::post::<Value>(pr, &path, &body)?;
    }
    Ok(format!("Approved {}", pr.label()))
}

fn calls(pr: &PullRequestUrl, note: Option<&ReviewNote>, head: &CommitId) -> Vec<(String, Value)> {
    let request = api_path::request(pr);
    match pr.forge() {
        Forge::GitHub => {
            let mut body = json!({ "event": "APPROVE", "commit_id": head.as_str() });
            if let Some(n) = note {
                body["body"] = json!(n.as_str());
            }
            vec![(format!("{request}/reviews"), body)]
        }
        Forge::GitLab => {
            // `sha` makes GitLab refuse when the request got commits the reviewer has not seen.
            let mut out = vec![(format!("{request}/approve"), json!({ "sha": head.as_str() }))];
            out.extend(note.map(|n| (format!("{request}/notes"), json!({ "body": n.as_str() }))));
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head() -> CommitId {
        CommitId::new(&"a".repeat(40)).unwrap()
    }

    #[test]
    fn github_sends_one_review_tied_to_the_reviewed_commit() {
        let pr = PullRequestUrl::parse("https://github.com/o/r/pull/3").unwrap();
        let note = ReviewNote::new("LGTM").unwrap();
        assert_eq!(calls(&pr, Some(&note), &head()), vec![("repos/o/r/pulls/3/reviews".to_string(), json!({ "event": "APPROVE", "commit_id": head().as_str(), "body": "LGTM" }))]);
        assert_eq!(calls(&pr, None, &head())[0].1, json!({ "event": "APPROVE", "commit_id": head().as_str() }));
    }

    #[test]
    fn gitlab_approves_the_reviewed_commit_and_comments_separately() {
        let pr = PullRequestUrl::parse("https://gitlab.com/g/p/-/merge_requests/4").unwrap();
        let note = ReviewNote::new("LGTM").unwrap();
        assert_eq!(
            calls(&pr, Some(&note), &head()),
            vec![
                ("projects/g%2Fp/merge_requests/4/approve".to_string(), json!({ "sha": head().as_str() })),
                ("projects/g%2Fp/merge_requests/4/notes".to_string(), json!({ "body": "LGTM" })),
            ]
        );
        assert_eq!(calls(&pr, None, &head()).len(), 1);
    }
}
