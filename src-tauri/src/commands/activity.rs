//! The activity journal: what gicio runs in the background, for the activity log panel.

use gicio_core::activity::{self, ActivityEntry};
use tauri::{AppHandle, Emitter};

/// Sends every change of the journal to the window as `activity` events.
pub fn forward_to(app: AppHandle) {
    activity::subscribe(move |event| {
        let _ = app.emit("activity", event);
    });
}

#[tauri::command]
pub fn activity_log() -> Vec<ActivityEntry> {
    activity::entries()
}

/// Forgets the runs that ended; returns the ones still going.
#[tauri::command]
pub fn clear_activity_log() -> Vec<ActivityEntry> {
    activity::clear()
}
