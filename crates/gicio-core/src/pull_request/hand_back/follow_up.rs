//! A new request of the reviewer's own, from a branch of theirs into the reviewed request's branch,
//! assigned to the reviewed request's author, who can take the suggested changes or leave them.

use super::super::comments::cli;
use super::super::{Forge, PullRequestUrl};
use super::{api_path, BranchName, RequestAuthor, RequestTitle};
use anyhow::Result;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Created {
    #[serde(alias = "web_url")]
    html_url: String,
    #[serde(alias = "iid")]
    number: u64,
}

/// The new request, and whether assigning it failed (it is there either way).
pub struct Opened {
    pub url: String,
    pub unassigned: Option<String>,
}

/// Opens it in the reviewed request's project.
pub fn open(pr: &PullRequestUrl, branch: &BranchName, into: &BranchName, title: &RequestTitle, author: &RequestAuthor) -> Result<Opened> {
    let (path, body) = request(pr, branch, into, title, author);
    let created: Created = cli::post(pr, &path, &body)?;
    // GitLab assigns while creating; GitHub takes assignees on the request's issue.
    let unassigned = match pr.forge() {
        Forge::GitLab => None,
        Forge::GitHub => {
            let path = format!("{}/issues/{}/assignees", api_path::github_repo(pr.project()), created.number);
            cli::post::<Value>(pr, &path, &json!({ "assignees": [author.username] })).err().map(|e| format!("{e:#}"))
        }
    };
    Ok(Opened { url: created.html_url, unassigned })
}

fn request(pr: &PullRequestUrl, branch: &BranchName, into: &BranchName, title: &RequestTitle, author: &RequestAuthor) -> (String, Value) {
    let description = format!("Changes suggested while reviewing {} ({pr}).", pr.label());
    match pr.forge() {
        Forge::GitHub => (
            format!("{}/pulls", api_path::github_repo(pr.project())),
            json!({ "title": title.as_str(), "head": branch.as_str(), "base": into.as_str(), "body": description }),
        ),
        Forge::GitLab => {
            let mut body = json!({ "title": title.as_str(), "source_branch": branch.as_str(), "target_branch": into.as_str(), "description": description });
            if let Some(id) = author.gitlab_id {
                body["assignee_id"] = json!(id);
            }
            (format!("{}/merge_requests", api_path::gitlab_project(pr.project())), body)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_the_reviewed_branch_and_its_author() {
        let (b, into, t) = (BranchName::new("review/mr-4").unwrap(), BranchName::new("feature").unwrap(), RequestTitle::new("Fixes").unwrap());
        let author = RequestAuthor { username: "ann".into(), gitlab_id: Some(7) };
        let pr = PullRequestUrl::parse("https://gitlab.com/g/p/-/merge_requests/4").unwrap();
        let (path, body) = request(&pr, &b, &into, &t, &author);
        assert_eq!(path, "projects/g%2Fp/merge_requests");
        assert_eq!((body["source_branch"].as_str(), body["target_branch"].as_str(), body["assignee_id"].as_u64()), (Some("review/mr-4"), Some("feature"), Some(7)));
        let pr = PullRequestUrl::parse("https://github.com/o/r/pull/4").unwrap();
        let (path, body) = request(&pr, &b, &into, &t, &author);
        assert_eq!(path, "repos/o/r/pulls");
        assert_eq!((body["head"].as_str(), body["base"].as_str()), (Some("review/mr-4"), Some("feature")));
    }

    #[test]
    fn reads_the_address_of_either_forge() {
        let gh: Created = serde_json::from_str(r#"{"html_url":"https://github.com/o/r/pull/5","number":5}"#).unwrap();
        let gl: Created = serde_json::from_str(r#"{"web_url":"https://gitlab.com/g/p/-/merge_requests/5","iid":5}"#).unwrap();
        assert_eq!((gh.number, gl.number), (5, 5));
        assert!(gh.html_url.ends_with("/5") && gl.html_url.ends_with("/5"));
    }
}
