//! Comments on a request: read from the forge into the review's discussions, and the reviewer's
//! messages posted back. Both go through the forge's own CLI (`gh api`, `glab api`) and its sign-in.

pub(super) mod cli;
mod discussion;
mod github;
mod gitlab;
mod ids;
mod line_pair;
mod target;
mod timestamp;

pub use discussion::{RemoteAnchor, RemoteDiscussion, RemoteNote};
pub use ids::{GitLabDiscussionId, RemoteNoteId, RemoteThread};
pub use line_pair::paired_line;
pub use target::{CommentTarget, InlinePosition, Posted};

use super::{Forge, PullRequestUrl};
use crate::domain::CommitId;
use anyhow::Result;

/// Every discussion of the request. `head` is the commit the review shows.
pub fn fetch(pr: &PullRequestUrl, head: &CommitId) -> Result<Vec<RemoteDiscussion>> {
    match pr.forge() {
        Forge::GitHub => github::fetch(pr),
        Forge::GitLab => gitlab::fetch(pr, head),
    }
}

/// Posts `body` where `target` says. `head` is the commit the line numbers are counted in.
pub fn post(pr: &PullRequestUrl, target: &CommentTarget, body: &str, head: &CommitId) -> Result<Posted> {
    match pr.forge() {
        Forge::GitHub => github::post(pr, target, body, head),
        Forge::GitLab => gitlab::post(pr, target, body, head),
    }
}
