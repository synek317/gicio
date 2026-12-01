use crate::command_error::CommandError;
use crate::off_main::off_main;
use crate::publish::{err, publish};
use gicio_core::diff::FileDiff;
use gicio_core::domain::{ChangeId, FilePath};
use gicio_core::review::{Author, Message, MessageKind, Session, Snapshot};
use tauri::AppHandle;

/// What one AI job changed: each file before it against right after it.
#[tauri::command]
pub async fn change_diff(app: AppHandle, id: ChangeId) -> Result<Vec<FileDiff>, CommandError> {
    off_main(&app, move |_, state| state.session()?.change_diff(&id).map_err(err)).await
}

/// A note about the reviewer's decision in the conversation the change came from.
fn note(s: &mut Session, id: &ChangeId, body: String) {
    let msg = Message::new(Author::System, MessageKind::Text, body);
    match s.state.changes.iter().find(|c| &c.id == id).and_then(|c| c.discussion.clone()) {
        Some(t) => {
            let _ = s.push_message(&t, msg);
        }
        None => s.state.chat.push(msg),
    }
}

/// Keeps an AI change: the lines it wrote count as reviewed.
#[tauri::command]
pub async fn accept_change(app: AppHandle, id: ChangeId) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.accept_change(&id).map_err(err)?;
        let files = s.change_files(&id);
        note(&mut s, &id, format!("You kept the changes in {files}."));
        Ok(publish(app, &s))
    })
    .await
}

/// Undoes an AI change; returns the files left alone because they were edited again since.
#[tauri::command]
pub async fn reject_change(app: AppHandle, id: ChangeId) -> Result<(Snapshot, Vec<FilePath>), CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        let skipped = s.reject_change(&id).map_err(err)?;
        let files = s.change_files(&id);
        note(&mut s, &id, format!("You undid the changes in {files}."));
        Ok((publish(app, &s), skipped))
    })
    .await
}

/// Leaves an AI change as it is: out of To do, the code stays, its lines are reviewed like the rest.
#[tauri::command]
pub async fn dismiss_change(app: AppHandle, id: ChangeId) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.dismiss_change(&id).map_err(err)?;
        let files = s.change_files(&id);
        note(&mut s, &id, format!("You left the changes in {files} as they are, to review like the rest."));
        Ok(publish(app, &s))
    })
    .await
}
