use super::{fetch, local_clone, metadata, progress, worktree, GicioHome, LegacyDirs, PullRequestInfo, PullRequestUrl};
use crate::domain::{GitRef, RepoRoot};
use anyhow::Result;
use serde::Serialize;
use std::path::PathBuf;

/// Where gicio keeps what it needs for requests.
pub struct PullRequestDirs {
    pub home: GicioHome,
    /// Where versions before `~/.gicio` kept them, still used for review copies made there.
    pub legacy: Option<LegacyDirs>,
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

/// Fetches the request into a local clone (see `local_clone::find_or_clone`) and checks it out in
/// its review copy, or brings that copy up to date. Its review is kept in `GicioHome::progress`.
pub fn prepare(pr: &PullRequestUrl, candidates: &[PathBuf], dirs: &PullRequestDirs) -> Result<PreparedPullRequest> {
    let dir = review_copy(pr, dirs);
    let clone = local_clone::find_or_clone(pr, &dir, candidates, dirs)?;
    let meta = metadata::fetch(pr);
    let fetched = fetch::fetch(&clone, pr, meta.as_ref().map(|m| &m.target_branch))?;
    let checkout = worktree::check_out(&clone.root, &dir, &fetched, &pr.label())?;
    progress::adopt(&checkout.root, &dirs.home.progress(pr)?)?;
    Ok(PreparedPullRequest {
        repo: checkout.root,
        base: checkout.base,
        info: PullRequestInfo { url: pr.clone(), title: meta.as_ref().map(|m| m.title.trim().to_string()) },
        description: meta.as_ref().map(metadata::Metadata::intent),
        warning: checkout.warning,
    })
}

/// The review copy made by a version before `~/.gicio` while it is there, else the one in
/// `~/.gicio`.
fn review_copy(pr: &PullRequestUrl, dirs: &PullRequestDirs) -> PathBuf {
    let old = dirs.legacy.as_ref().map(|l| l.review_copy(pr)).filter(|d| worktree::existing(d).is_some());
    old.unwrap_or_else(|| dirs.home.review_copy(pr))
}
