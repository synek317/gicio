use crate::command_error::CommandError;
use crate::off_main::off_main;
use crate::publish::publish;
use gicio_core::review::{LineKey, MarkStatus, Snapshot};
use tauri::AppHandle;

/// `status: null` resets lines back to pending.
#[tauri::command]
pub async fn set_marks(app: AppHandle, keys: Vec<LineKey>, status: Option<MarkStatus>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.set_marks(keys, status);
        Ok(publish(app, &s))
    })
    .await
}

#[tauri::command]
pub async fn undo(app: AppHandle) -> Result<Snapshot, CommandError> {
    off_main(&app, |app, state| {
        let mut s = state.session()?;
        s.undo();
        Ok(publish(app, &s))
    })
    .await
}
