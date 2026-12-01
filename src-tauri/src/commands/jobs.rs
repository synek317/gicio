use crate::command_error::CommandError;
use crate::jobs::JobId;
use crate::off_main::{blocking, off_main};
use crate::publish::publish;
use crate::state::AppState;
use gicio_core::ai::AiBackend;
use gicio_core::review::Snapshot;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn list_jobs(state: State<'_, AppState>) -> Vec<crate::jobs::JobInfo> {
    state.jobs.list()
}

#[tauri::command]
pub fn cancel_job(app: AppHandle, state: State<'_, AppState>, id: JobId) {
    state.jobs.cancel(&app, &id);
}

/// Switches engine, model or reasoning effort for the following AI calls.
#[tauri::command]
pub async fn set_backend(app: AppHandle, backend: AiBackend) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.state.backend = backend;
        s.touch();
        Ok(publish(app, &s))
    })
    .await
}

/// Which AI command-line tools can be found (the app's PATH plus the usual install locations).
#[tauri::command]
pub async fn ai_tools() -> Result<std::collections::HashMap<&'static str, bool>, CommandError> {
    blocking(|| Ok(["claude", "codex", "copilot"].into_iter().map(|t| (t, gicio_core::ai::resolve_program(t).is_some())).collect())).await
}

/// Models the given AI command-line tool names in its help, for suggestions in the model picker.
#[tauri::command]
pub async fn ai_models(program: String) -> Vec<String> {
    match program.as_str() {
        "claude" | "codex" | "copilot" => gicio_core::ai::detect_models(&program).await,
        _ => Vec::new(),
    }
}
