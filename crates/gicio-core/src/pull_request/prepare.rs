use super::{fetch, local_clone, metadata, worktree, PullRequestInfo, PullRequestUrl};
use crate::domain::{GitRef, RepoRoot};
use anyhow::Result;
use serde::Serialize;
use std::path::PathBuf;

/// Where gicio keeps what it needs for requests.
pub struct PullRequestDirs {
    /// Its own clones of projects the reviewer has no clone of.
    pub clones: PathBuf,
    /// The review copies, one per request.
    pub worktrees: PathBuf,
}

/// A request ready to be reviewed like any other change: everything since `base` in `repo`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreparedPullRequest {
    /// The review copy, with the request's latest commit checked out.
    pub repo: RepoRoot,
    pub base: GitRef,
    pub info: PullRequestInfo,
    /// Title and description of the request, as the review's description; `None` without the
    /// forge's CLI (then the commit messages are used).
    pub description: Option<String>,
    pub warning: Option<String>,
}

/// Fetches the request into a local clone (the first of `candidates` that is one, else gicio's
/// own) and checks it out in its review copy, or brings that copy up to date.
pub fn prepare(pr: &PullRequestUrl, candidates: &[PathBuf], dirs: &PullRequestDirs) -> Result<PreparedPullRequest> {
    let clone = local_clone::find_or_clone(pr, candidates, &dirs.clones)?;
    let meta = metadata::fetch(pr);
    let fetched = fetch::fetch(&clone, pr, meta.as_ref().map(|m| &m.target_branch))?;
    let name = format!("{}-{}-{}", pr.project().name(), pr.forge().tag(), pr.number());
    let dir = dirs.worktrees.join(pr.host().dir()).join(pr.project().dir()).join(name);
    let checkout = worktree::check_out(&clone.root, &dir, &fetched, &pr.label())?;
    Ok(PreparedPullRequest {
        repo: checkout.root,
        base: checkout.base,
        info: PullRequestInfo { url: pr.clone(), title: meta.as_ref().map(|m| m.title.trim().to_string()) },
        description: meta.as_ref().map(metadata::Metadata::intent),
        warning: checkout.warning,
    })
}
