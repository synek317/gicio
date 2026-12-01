//! The files of the repository under review, for going to any of them by name (⌘P).

use crate::command_error::CommandError;
use crate::off_main::blocking;
use crate::publish::err;
use crate::state::AppState;
use gicio_core::domain::FilePath;
use gicio_core::git;
use tauri::State;

/// Every file git knows about or would add (tracked plus untracked, not ignored), sorted.
#[tauri::command]
pub async fn repo_files(state: State<'_, AppState>) -> Result<Vec<FilePath>, CommandError> {
    let root = state.session()?.state.repo.clone();
    blocking(move || git::listed_files(&root).map_err(err)).await
}
