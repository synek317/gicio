//! One thing gicio keeps on disk, as listed in the Sessions view.

use super::summary::ReviewProgress;
use super::unsaved::Unsaved;
use crate::domain::Timestamp;
use crate::pull_request::PullRequestUrl;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Names an item across listing and deleting. Deleting lists again and goes by what it finds, so an
/// id never leads to a path that was not found as gicio's.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ItemId(String);

impl ItemId {
    pub fn request(key: &str) -> Self {
        Self(format!("request:{key}"))
    }

    pub fn local(file: &std::path::Path) -> Self {
        Self(format!("local:{}", file.display()))
    }

    pub fn clone_of(dir: &std::path::Path) -> Self {
        Self(format!("clone:{}", dir.display()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemKind {
    /// The review of a pull or merge request: its review copy and its progress.
    Request,
    /// The review of a repository's own changes, kept in its git directory.
    Local,
    /// gicio's own clone of a project, which requests are fetched into.
    Clone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Location {
    /// `~/.gicio`.
    Home,
    /// The app's data directory, used by versions before `~/.gicio`.
    Legacy,
    /// A git directory of the reviewer's own repository.
    Repository,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredItem {
    pub id: ItemId,
    pub kind: ItemKind,
    pub location: Location,
    /// `group/project MR !12`, or the repository's name.
    pub title: String,
    /// The request's title, or what a local review covers.
    pub detail: Option<String>,
    pub url: Option<PullRequestUrl>,
    /// The review copy, the reviewed repository or the clone.
    pub dir: Option<PathBuf>,
    /// Everything deleting the item removes.
    pub paths: Vec<PathBuf>,
    /// Bytes on disk.
    pub size: u64,
    /// When the review was started (the clone made).
    pub created: Option<Timestamp>,
    /// Last change.
    pub modified: Option<Timestamp>,
    pub progress: Option<ReviewProgress>,
    /// Only reviews moved aside when one was started fresh.
    pub set_aside: bool,
    pub unsaved: Unsaved,
    /// Review copies made from this clone: it cannot go before them.
    pub used_by: Vec<PathBuf>,
    /// The review open in gicio right now: it cannot be deleted.
    pub open: bool,
    /// Belongs to the project the reviewer is working on (see `CurrentProject`).
    pub current: bool,
}
