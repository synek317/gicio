//! The Sessions view: what gicio keeps on disk between reviews, and cleaning it up.

use crate::command_error::CommandError;
use crate::commands::pull_request::gicio_home;
use crate::publish::err;
use crate::state::AppState;
use gicio_core::pull_request::{LegacyDirs, PullRequestUrl, RequestState};
use gicio_core::store::{ReviewFile, StoreKey};
use gicio_core::stored::{self, CurrentProject, Deleted, ItemId, OpenReview, StorageRoots, StoredItem};
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

pub fn roots(app: &AppHandle) -> Result<StorageRoots, CommandError> {
    Ok(StorageRoots::new(gicio_home(app)?, app.path().app_data_dir().ok().map(LegacyDirs::new)))
}

/// The review open now and the file it is kept in.
fn open_review(app: &AppHandle, state: &State<'_, AppState>) -> Option<OpenReview> {
    let s = state.session().ok()?;
    let repo = s.state.repo.clone();
    let file = match &s.state.pull_request {
        Some(pr) => gicio_home(app).ok()?.progress(&pr.url).ok()?,
        None => ReviewFile::in_repo(&repo, &StoreKey::for_base(&s.state.base_ref)).ok()?,
    };
    Some(OpenReview { repo: repo.path().to_path_buf(), file: file.path().to_path_buf() })
}

/// `repos`: the repositories the reviewer opened before, whose own reviews are listed too.
/// `current_repo` and `current_request` name the project the reviewer is working on: the items
/// that belong to it are marked `current`.
#[tauri::command]
pub async fn list_stored(app: AppHandle, state: State<'_, AppState>, repos: Vec<PathBuf>, current_repo: Option<PathBuf>, current_request: Option<PullRequestUrl>) -> Result<Vec<StoredItem>, CommandError> {
    let roots = roots(&app)?;
    let open = open_review(&app, &state);
    tauri::async_runtime::spawn_blocking(move || {
        let mut items = stored::list(&roots, &repos, open.as_ref());
        if let Some(project) = CurrentProject::new(current_repo.as_deref(), current_request.as_ref()) {
            project.mark(&mut items);
        }
        items
    })
    .await
    .map_err(err)
}

/// Deletes what the reviewer confirmed; `accept_unsaved` are the items whose unsaved work they
/// agreed to lose.
#[tauri::command]
pub async fn delete_stored(app: AppHandle, state: State<'_, AppState>, ids: Vec<ItemId>, accept_unsaved: Vec<ItemId>, repos: Vec<PathBuf>) -> Result<Deleted, CommandError> {
    let roots = roots(&app)?;
    let open = open_review(&app, &state);
    tauri::async_runtime::spawn_blocking(move || stored::delete(&roots, &repos, open.as_ref(), stored::Request { ids: &ids, accept_unsaved: &accept_unsaved }))
        .await
        .map_err(err)
}

/// Whether each request is still open, as the forge's CLI tells (`None` where it cannot).
#[tauri::command]
pub async fn pull_request_states(urls: Vec<PullRequestUrl>) -> Result<Vec<Option<RequestState>>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || std::thread::scope(|s| urls.iter().map(|u| s.spawn(move || RequestState::fetch(u))).collect::<Vec<_>>().into_iter().map(|h| h.join().ok().flatten()).collect()))
        .await
        .map_err(err)
}
