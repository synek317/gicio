//! The reviews kept for the review about to be started: asked about on the start screen, to
//! continue one of them, or start anew next to them or in their place.

use crate::command_error::CommandError;
use crate::commands::pull_request::gicio_home;
use crate::commands::stored::roots;
use crate::publish::err;
use gicio_core::domain::GitRef;
use gicio_core::pull_request::PullRequestUrl;
use gicio_core::store::{ReviewFile, StoreKey};
use gicio_core::stored::{self, KeptName, KeptReview};
use serde::Deserialize;
use std::path::PathBuf;
use tauri::AppHandle;

/// What the start screen is about to review.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReviewTarget {
    /// A repository's own changes since `base` (`HEAD`: uncommitted ones).
    Repository { repo: PathBuf, base: GitRef },
    /// A pull or merge request, before it is fetched.
    Request { url: PullRequestUrl },
}

/// The file the review of `target` is kept in. Blocking: it asks git where the repository is.
pub fn review_file(app: &AppHandle, target: &ReviewTarget) -> Result<ReviewFile, CommandError> {
    match target {
        ReviewTarget::Request { url } => gicio_home(app)?.progress(url).map_err(err),
        ReviewTarget::Repository { repo, base } => {
            let root = gicio_core::git::toplevel(repo).map_err(err)?;
            ReviewFile::in_repo(&root, &StoreKey::for_base(base)).map_err(err)
        }
    }
}

#[tauri::command]
pub async fn kept_reviews(app: AppHandle, target: ReviewTarget) -> Result<Vec<KeptReview>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || Ok(stored::kept(&review_file(&app, &target)?))).await.map_err(err)?
}

/// Deletes the kept reviews the reviewer chose (their files only: a request's review copy stays).
#[tauri::command]
pub async fn discard_kept_reviews(app: AppHandle, target: ReviewTarget, names: Vec<KeptName>) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || stored::discard(&roots(&app)?, &review_file(&app, &target)?, &names).map_err(err)).await.map_err(err)?
}
