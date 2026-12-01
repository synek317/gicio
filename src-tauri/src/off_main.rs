//! Work done off the window's thread. Tauri runs a synchronous command on the main thread, so git,
//! the disk, or waiting for the review while a background job or the watcher holds it would freeze
//! the window; commands hand such work to [`off_main`] instead.

use crate::command_error::CommandError;
use crate::publish::err;
use crate::state::AppState;
use tauri::{AppHandle, Manager};

/// Runs `work` on a blocking thread and waits for it without blocking anyone.
pub async fn off_main<T: Send + 'static>(app: &AppHandle, work: impl FnOnce(&AppHandle, &AppState) -> Result<T, CommandError> + Send + 'static) -> Result<T, CommandError> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || work(&app, &app.state::<AppState>())).await.map_err(err)?
}

/// Like [`off_main`], for work that needs no app state (reading a file, asking git).
pub async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, CommandError> + Send + 'static) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(err)?
}
