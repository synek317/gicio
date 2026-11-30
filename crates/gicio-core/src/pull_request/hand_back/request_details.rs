//! What the forge's API says about the request: its latest commit, its author, and the branch it
//! brings its commits from (in the request's own project, or in a fork of it).

use super::super::comments::cli;
use super::super::{Forge, ProjectPath, PullRequestUrl};
use super::{api_path, BranchName};
use crate::domain::CommitId;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestDetails {
    /// The request's latest commit on the forge.
    #[serde(skip)]
    pub head: CommitId,
    pub author: RequestAuthor,
    /// Where the branch lives.
    #[serde(serialize_with = "as_string")]
    pub project: ProjectPath,
    pub branch: BranchName,
    /// The branch is in a fork, not in the request's own project.
    pub fork: bool,
    /// The request is still open.
    pub open: bool,
}

/// Who opened the request: a new request gets assigned to them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestAuthor {
    /// The user name people see (and GitHub assigns by).
    pub username: String,
    /// GitLab assigns by user id.
    #[serde(skip)]
    pub gitlab_id: Option<u64>,
}

fn as_string<S: Serializer>(p: &ProjectPath, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(p.as_str())
}

#[derive(Deserialize)]
struct GhRepo {
    full_name: String,
}

#[derive(Deserialize)]
struct GhUser {
    login: String,
}

#[derive(Deserialize)]
struct GhHead {
    #[serde(rename = "ref")]
    branch: String,
    sha: String,
    repo: Option<GhRepo>,
}

#[derive(Deserialize)]
struct GhPull {
    state: String,
    user: GhUser,
    head: GhHead,
}

#[derive(Deserialize)]
struct GlUser {
    id: u64,
    username: String,
}

#[derive(Deserialize)]
struct GlMerge {
    state: String,
    sha: String,
    author: GlUser,
    source_branch: String,
    source_project_id: u64,
    target_project_id: u64,
}

#[derive(Deserialize)]
struct GlProject {
    path_with_namespace: String,
}

pub fn fetch(pr: &PullRequestUrl) -> Result<RequestDetails> {
    let path = api_path::request(pr);
    match pr.forge() {
        Forge::GitHub => from_github(pr, cli::get(pr, &path)?),
        Forge::GitLab => {
            let mr: GlMerge = cli::get(pr, &path)?;
            let fork = (mr.source_project_id != mr.target_project_id)
                .then(|| cli::get::<GlProject>(pr, &format!("projects/{}", mr.source_project_id)))
                .transpose()?;
            from_gitlab(pr, mr, fork.map(|p| p.path_with_namespace))
        }
    }
}

fn from_github(pr: &PullRequestUrl, p: GhPull) -> Result<RequestDetails> {
    let repo = p.head.repo.context("the branch of this pull request is gone (its fork was deleted)")?;
    let project = ProjectPath::new(&repo.full_name)?;
    let fork = !project.same_as(pr.project());
    Ok(RequestDetails {
        head: CommitId::new(&p.head.sha)?,
        author: RequestAuthor { username: p.user.login, gitlab_id: None },
        project,
        branch: BranchName::new(&p.head.branch)?,
        fork,
        open: p.state == "open",
    })
}

fn from_gitlab(pr: &PullRequestUrl, mr: GlMerge, fork_path: Option<String>) -> Result<RequestDetails> {
    let project = match &fork_path {
        Some(path) => ProjectPath::new(path)?,
        None => pr.project().clone(),
    };
    Ok(RequestDetails {
        head: CommitId::new(&mr.sha)?,
        author: RequestAuthor { username: mr.author.username, gitlab_id: Some(mr.author.id) },
        project,
        branch: BranchName::new(&mr.source_branch)?,
        fork: fork_path.is_some(),
        open: mr.state == "opened",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha() -> String {
        "a".repeat(40)
    }

    fn gh(json: &str) -> Result<RequestDetails> {
        from_github(&PullRequestUrl::parse("https://github.com/Owner/Repo/pull/1").unwrap(), serde_json::from_str(&json.replace("SHA", &sha())).unwrap())
    }

    #[test]
    fn github_branch_author_and_fork() {
        let b = gh(r#"{"state":"open","user":{"login":"ann"},"head":{"ref":"feature/x","sha":"SHA","repo":{"full_name":"owner/repo"}}}"#).unwrap();
        assert_eq!((b.branch.as_str(), b.fork, b.open, b.author.username.as_str(), b.head.as_str()), ("feature/x", false, true, "ann", sha().as_str()));
        let b = gh(r#"{"state":"closed","user":{"login":"bob"},"head":{"ref":"x","sha":"SHA","repo":{"full_name":"someone/repo"}}}"#).unwrap();
        assert_eq!((b.project.as_str(), b.fork, b.open), ("someone/repo", true, false));
        assert!(gh(r#"{"state":"open","user":{"login":"x"},"head":{"ref":"x","sha":"SHA","repo":null}}"#).is_err());
    }

    #[test]
    fn gitlab_same_project_and_fork() {
        let pr = PullRequestUrl::parse("https://gitlab.com/g/p/-/merge_requests/2").unwrap();
        let mr = |json: &str| serde_json::from_str::<GlMerge>(&json.replace("SHA", &sha())).unwrap();
        let same = from_gitlab(&pr, mr(r#"{"state":"opened","sha":"SHA","author":{"id":7,"username":"ann"},"source_branch":"fix","source_project_id":1,"target_project_id":1}"#), None).unwrap();
        assert_eq!((same.project.as_str(), same.fork, same.open, same.author.gitlab_id), ("g/p", false, true, Some(7)));
        let fork = from_gitlab(&pr, mr(r#"{"state":"merged","sha":"SHA","author":{"id":7,"username":"ann"},"source_branch":"fix","source_project_id":2,"target_project_id":1}"#), Some("me/p".into())).unwrap();
        assert_eq!((fork.project.as_str(), fork.fork, fork.open), ("me/p", true, false));
    }
}
