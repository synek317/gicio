//! File operations from the file list (right-click a file): rename, duplicate, delete.

use crate::command_error::CommandError;
use crate::off_main::off_main;
use crate::publish::{err, publish};
use gicio_core::domain::{ChunkId, FilePath};
use gicio_core::review::Snapshot;
use tauri::AppHandle;

/// Renames (moves) a working-tree file; what that adds to the change counts as the reviewer's own.
#[tauri::command]
pub async fn rename_file(app: AppHandle, from: FilePath, to: FilePath, after: Option<ChunkId>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.rename_file(&from, &to, after).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

/// Copies a working-tree file to a new one; the copy counts as accepted.
#[tauri::command]
pub async fn duplicate_file(app: AppHandle, from: FilePath, to: FilePath, after: Option<ChunkId>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.duplicate_file(&from, &to, after).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

/// Deletes a working-tree file; the removal counts as accepted.
#[tauri::command]
pub async fn delete_file(app: AppHandle, path: FilePath, after: Option<ChunkId>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.delete_file(&path, after).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}
