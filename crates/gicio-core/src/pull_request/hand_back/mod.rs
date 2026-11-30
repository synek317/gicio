//! Wrapping up the review of a request on the forge: the verdict (approve, request changes, or a
//! comment) and what to do with changes made in the review copy (push them to the request's own
//! branch, or to a new branch with a request of its own into the reviewed one). Everything here
//! acts on the forge, so the app asks the reviewer to confirm before calling it.

mod api_path;
mod branch_name;
mod follow_up;
mod local_changes;
mod plan;
mod push;
mod request_title;
mod source_branch;
mod verdict;
mod verdict_note;

pub use branch_name::BranchName;
pub use local_changes::{LocalChange, LocalChangeKind};
pub use plan::{ChangesPlan, HandBack, VerdictPlan};
pub use request_title::RequestTitle;
pub use source_branch::SourceBranch;
pub use verdict::Verdict;
pub use verdict_note::VerdictNote;

use super::PullRequestUrl;
use crate::domain::RepoRoot;
use anyhow::{bail, Result};
use push::BranchState;
use serde::Serialize;

/// What the wrap-up dialog shows before the reviewer chooses.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HandBackInfo {
    /// `PR #12` or `MR !12`.
    pub label: String,
    pub forge: super::Forge,
    /// What would be committed.
    pub changes: Vec<LocalChange>,
    /// The request's branch, when the forge's CLI could tell it.
    pub source: Option<SourceBranch>,
    /// Why it could not.
    pub source_error: Option<String>,
    /// A name for a new branch with the reviewer's changes.
    pub suggested_branch: BranchName,
}

pub fn info(root: &RepoRoot, pr: &PullRequestUrl) -> Result<HandBackInfo> {
    let changes = local_changes::list(root)?;
    let (source, source_error) = match source_branch::fetch(pr) {
        Ok(s) => (Some(s), None),
        Err(e) => (None, Some(format!("{e:#}"))),
    };
    let suggested_branch = BranchName::new(&format!("review/{}-{}", pr.forge().tag(), pr.number()))?;
    Ok(HandBackInfo { label: pr.label(), forge: pr.forge(), changes, source, source_error, suggested_branch })
}

/// Does what the reviewer confirmed, changes first (so a verdict can cover them); returns what
/// happened. When a step fails, the error says which steps were done before it.
pub fn run(root: &RepoRoot, pr: &PullRequestUrl, plan: &HandBack) -> Result<Vec<String>> {
    let mut done = Vec::new();
    match run_steps(root, pr, plan, &mut done) {
        Ok(()) => Ok(done),
        Err(e) if done.is_empty() => Err(e),
        Err(e) => bail!("{}. But then: {e:#}", done.join(". ")),
    }
}

fn run_steps(root: &RepoRoot, pr: &PullRequestUrl, plan: &HandBack, done: &mut Vec<String>) -> Result<()> {
    let mut head = local_changes::head(root)?;
    if let Some(changes) = &plan.changes {
        head = hand_back_changes(root, pr, changes, done)?.unwrap_or(head);
    }
    if let Some(v) = &plan.verdict {
        done.push(verdict::submit(pr, v.verdict, v.note.as_ref(), &head)?);
    }
    Ok(())
}

/// Commits and pushes the review copy's changes; returns the request's new latest commit when they
/// went to its own branch.
fn hand_back_changes(root: &RepoRoot, pr: &PullRequestUrl, plan: &ChangesPlan, done: &mut Vec<String>) -> Result<Option<crate::domain::CommitId>> {
    if local_changes::list(root)?.is_empty() {
        bail!("the review copy has no changes to commit");
    }
    let source = source_branch::fetch(pr)?;
    if !source.open {
        bail!("{} is no longer open", pr.label());
    }
    let reviewed = local_changes::head(root)?;
    let short = |c: &crate::domain::CommitId| c.as_str().chars().take(8).collect::<String>();
    match plan {
        ChangesPlan::PushToSource { message } => {
            if !source.writable {
                bail!("{} comes from a fork whose author does not allow others to push to it: push to a new branch instead", pr.label());
            }
            let commit = local_changes::commit_all(root, message)?;
            if let Err(e) = push::push(root, pr, &source.project, &source.branch, BranchState::Existing) {
                local_changes::uncommit(root, &reviewed)?;
                return Err(e);
            }
            done.push(format!("Pushed {} to {} of {}", short(&commit), source.branch, source.project));
            Ok(Some(commit))
        }
        ChangesPlan::NewRequest { message, branch, title } => {
            if source.fork {
                bail!("{} comes from a fork, so a request into its branch would have to be opened in that fork; push to the request's branch instead, or open it there yourself", pr.label());
            }
            let commit = local_changes::commit_all(root, message)?;
            if let Err(e) = push::push(root, pr, pr.project(), branch, BranchState::New) {
                local_changes::uncommit(root, &reviewed)?;
                return Err(e);
            }
            done.push(format!("Pushed {} to the new branch {branch}", short(&commit)));
            let url = follow_up::open(pr, branch, &source.branch, title)?;
            done.push(format!("Opened {url} into {}", source.branch));
            Ok(None)
        }
    }
}
