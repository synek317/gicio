use crate::command_error::CommandError;
use crate::jobs::{run_ai_job, JobKind};
use crate::publish::err;
use crate::state::AppState;
use gicio_core::ai::{self, AccessMode};
use gicio_core::git;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn suggest_commit_message(app: AppHandle, state: State<'_, AppState>) -> Result<String, CommandError> {
    let (prompt, backend, repo) = {
        let s = state.session()?;
        let staged = git::staged_diff(&s.state.repo).map_err(err)?;
        if staged.trim().is_empty() {
            return Err("nothing is staged".into());
        }
        (ai::build_commit_prompt(&s, &staged, &state.settings.instructions()), s.state.backend.clone(), s.state.repo.clone())
    };
    let msg = run_ai_job(&app, JobKind::Commit, "Commit message", &backend, &repo, &prompt, AccessMode::ReadOnly).await?;
    Ok(msg.trim().trim_matches('`').trim().to_string())
}
