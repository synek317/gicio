use crate::command_error::CommandError;
use crate::settings::AppSettings;
use crate::state::AppState;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn get_app_settings(state: State<'_, AppState>) -> AppSettings {
    state.settings.get()
}

/// Off the main thread: a slow disk must not freeze the window.
#[tauri::command]
pub async fn save_app_settings(app: AppHandle, settings: AppSettings) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Manager;
        app.state::<AppState>().settings.save(&app, settings)
    })
    .await??;
    Ok(())
}
