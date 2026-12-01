use crate::command_error::CommandError;
use crate::jobs::{spawn_chat_job, ChatRequest};
use crate::off_main::off_main;
use crate::publish::publish;
use gicio_core::review::{Author, Message, MessageKind, Snapshot};
use tauri::AppHandle;

#[tauri::command]
pub async fn chat_send(app: AppHandle, body: String, allow_edits: bool) -> Result<Snapshot, CommandError> {
    let snap = off_main(&app, {
        let body = body.clone();
        move |app, state| {
            let mut s = state.session()?;
            if s.chat_busy {
                return Err("the AI is still answering".into());
            }
            s.state.chat.push(Message::new(Author::Human, MessageKind::Text, body.trim()));
            s.touch();
            Ok(publish(app, &s))
        }
    })
    .await?;
    spawn_chat_job(app, ChatRequest::Message { allow_edits }, body.trim().to_string());
    Ok(snap)
}

#[tauri::command]
pub async fn summarize(app: AppHandle) -> Result<(), CommandError> {
    if off_main(&app, |_, state| Ok(state.session()?.summary_busy)).await? {
        return Err("a summary is already being written".into());
    }
    spawn_chat_job(app, ChatRequest::Summary, "Summary of the change".into());
    Ok(())
}

#[tauri::command]
pub async fn clear_chat(app: AppHandle) -> Result<Snapshot, CommandError> {
    off_main(&app, |app, state| {
        let mut s = state.session()?;
        s.state.chat.clear();
        s.touch();
        Ok(publish(app, &s))
    })
    .await
}
