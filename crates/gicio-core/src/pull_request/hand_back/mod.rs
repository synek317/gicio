//! Wrapping up the review of a request on the forge, in one of three ways: approve it (changes in
//! the review copy stay there), hand the review copy's changes to the author as suggestions on the
//! request's lines, or commit them on a new branch with a request of their own into the reviewed
//! one. Everything here acts on the forge, so the app asks the reviewer to confirm first.

mod api_path;
mod approve;
mod branch_name;
mod follow_up;
mod local_changes;
mod plan;
mod post_suggestions;
mod push;
mod request_details;
mod request_title;
mod review_note;
mod suggestions;
mod unified;

pub use branch_name::BranchName;
pub use local_changes::{LocalChange, LocalChangeKind};
pub use plan::HandBack;
pub use request_details::{RequestAuthor, RequestDetails};
pub use request_title::RequestTitle;
pub use review_note::ReviewNote;

use super::PullRequestUrl;
use crate::domain::{CommitId, CommitMessage, RepoRoot};
use anyhow::{bail, Result};
use serde::Serialize;

/// What the wrap-up dialog shows before the reviewer chooses.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HandBackInfo {
    /// `PR #12` or `MR !12`.
    pub label: String,
    pub forge: super::Forge,
    /// What the reviewer (or the AI) changed in the review copy.
    pub changes: Vec<LocalChange>,
    /// The request as the forge's CLI tells it.
    pub details: Option<RequestDetails>,
    /// Why it could not.
    pub details_error: Option<String>,
    /// The request has commits the review copy does not show.
    pub stale: bool,
    /// A name for a new branch with the reviewer's changes.
    pub suggested_branch: BranchName,
}

pub fn info(root: &RepoRoot, pr: &PullRequestUrl) -> Result<HandBackInfo> {
    let changes = local_changes::list(root)?;
    let head = local_changes::head(root)?;
    let (details, details_error) = match request_details::fetch(pr) {
        Ok(d) => (Some(d), None),
        Err(e) => (None, Some(format!("{e:#}"))),
    };
    let stale = details.as_ref().is_some_and(|d| d.head != head);
    let suggested_branch = BranchName::new(&format!("review/{}-{}", pr.forge().tag(), pr.number()))?;
    Ok(HandBackInfo { label: pr.label(), forge: pr.forge(), changes, details, details_error, stale, suggested_branch })
}

/// The review copy's changes as one diff, for the AI to write a commit message from.
pub fn changes_diff(root: &RepoRoot) -> Result<String> {
    unified::all(root, &local_changes::head(root)?, &local_changes::list(root)?)
}

/// What happened, step by step, and the new request's address when one was opened.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HandedBack {
    pub done: Vec<String>,
    pub link: Option<String>,
}

/// Does what the reviewer confirmed. When a step fails after others, the error says what was done.
pub fn run(root: &RepoRoot, pr: &PullRequestUrl, plan: &HandBack) -> Result<HandedBack> {
    let details = request_details::fetch(pr)?;
    let head = local_changes::head(root)?;
    if !details.open {
        bail!("{} is no longer open", pr.label());
    }
    match plan {
        HandBack::Approve { note } => {
            ensure_current(pr, &details, &head)?;
            Ok(HandedBack { done: vec![approve::approve(pr, note.as_ref(), &head)?], link: None })
        }
        HandBack::Suggest { note } => {
            ensure_current(pr, &details, &head)?;
            Ok(HandedBack { done: post_suggestions::post(root, pr, note.as_ref(), &head)?, link: None })
        }
        HandBack::NewRequest { message, branch, title } => new_request(root, pr, &details, message, branch, title),
    }
}

/// Approving or commenting on lines only makes sense for the commit that was reviewed.
fn ensure_current(pr: &PullRequestUrl, details: &RequestDetails, head: &CommitId) -> Result<()> {
    if &details.head != head {
        bail!("{} has commits this review does not show: open its URL again to update the review first", pr.label());
    }
    Ok(())
}

fn new_request(root: &RepoRoot, pr: &PullRequestUrl, details: &RequestDetails, message: &CommitMessage, branch: &BranchName, title: &RequestTitle) -> Result<HandedBack> {
    if details.fork {
        bail!("{} comes from a fork, so a request into its branch would have to be opened in that fork", pr.label());
    }
    if local_changes::list(root)?.is_empty() {
        bail!("the review copy has no changes to commit");
    }
    let reviewed = local_changes::head(root)?;
    let commit = local_changes::commit_all(root, message)?;
    if let Err(e) = push::push_new_branch(root, pr, pr.project(), branch) {
        local_changes::uncommit(root, &reviewed)?;
        return Err(e);
    }
    let mut done = vec![format!("Committed {} and pushed it to the new branch {branch}", commit.short())];
    let opened = match follow_up::open(pr, branch, &details.branch, title, &details.author) {
        Ok(o) => o,
        Err(e) => bail!("{}. But opening the request failed: {e:#}", done[0]),
    };
    done.push(format!("Opened {} into {}", opened.url, details.branch));
    match opened.unassigned {
        None => done.push(format!("Assigned it to {}", details.author.username)),
        Some(e) => done.push(format!("Could not assign it to {}: {e}", details.author.username)),
    }
    Ok(HandedBack { done, link: Some(opened.url) })
}
