use crate::command_error::CommandError;
use crate::off_main::off_main;
use crate::publish::{err, publish};
use gicio_core::domain::CommitMessage;
use gicio_core::git;
use gicio_core::review::{Session, Snapshot};
use serde::Deserialize;
use tauri::AppHandle;

/// What to do with the accepted changes once the review is finished.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FinishAction {
    Nothing,
    Stage,
    Commit,
    Amend,
}

/// Stages exactly the accepted lines, whatever the stage mode (e.g. before suggesting a message).
#[tauri::command]
pub async fn stage_accepted(app: AppHandle) -> Result<(), CommandError> {
    off_main(&app, |_, state| state.session()?.stage_accepted().map_err(err)).await
}

/// Message of the last commit, to start an amend from.
#[tauri::command]
pub async fn last_commit_message(app: AppHandle) -> Result<String, CommandError> {
    off_main(&app, |_, state| {
        let repo = state.session()?.state.repo.clone();
        git::head_message(&repo).map_err(err)
    })
    .await
}

/// Applies `action` to the accepted changes; returns what happened, for the reviewer. Committing
/// runs the repository's hooks, which can take long: it all happens off the window's thread.
#[tauri::command]
pub async fn finish_review(app: AppHandle, action: FinishAction, message: Option<CommitMessage>) -> Result<(String, Snapshot), CommandError> {
    off_main(&app, move |app, state| finish(app, &mut *state.session()?, action, message.as_ref())).await
}

fn finish(app: &AppHandle, s: &mut Session, action: FinishAction, message: Option<&CommitMessage>) -> Result<(String, Snapshot), CommandError> {
    let needs_message = || message.ok_or("a commit message is required");
    let done = match action {
        FinishAction::Nothing => "Review finished".to_string(),
        FinishAction::Stage => {
            s.stage_accepted().map_err(err)?;
            "Accepted changes staged".to_string()
        }
        FinishAction::Commit => {
            let message = needs_message()?;
            s.stage_accepted().map_err(err)?;
            format!("Committed {}", git::commit(&s.state.repo, message).map_err(err)?)
        }
        FinishAction::Amend => {
            let message = needs_message()?;
            s.stage_accepted().map_err(err)?;
            format!("Amended the last commit: {}", git::amend(&s.state.repo, message).map_err(err)?)
        }
    };
    s.touch();
    Ok((done, publish(app, s)))
}

/// Closes gicio.
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
