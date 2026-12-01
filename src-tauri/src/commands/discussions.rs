use crate::command_error::CommandError;
use crate::jobs::spawn_discussion_job;
use crate::off_main::off_main;
use crate::publish::{err, publish};
use gicio_core::diff::Side;
use gicio_core::domain::{ChunkId, DiscussionId, FilePath};
use gicio_core::review::{Anchor, Author, DiscussionStatus, Message, MessageKind, Session, Snapshot};
use serde::Deserialize;
use tauri::AppHandle;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnchorInput {
    path: FilePath,
    side: Side,
    start: u32,
    end: u32,
}

/// What happens with a reviewer's message.
#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SendMode {
    /// The AI answers now (and may edit code if allowed).
    Ask,
    /// A comment the AI does not answer now: it waits in To do, from where the AI can answer all such
    /// comments at once (the only kind in reviews without AI).
    Note,
}

fn excerpt(s: &Session, a: &AnchorInput) -> String {
    s.excerpt_of(&a.path, a.side, a.start, a.end)
}

#[tauri::command]
pub async fn create_discussion(app: AppHandle, chunk: Option<ChunkId>, anchor: Option<AnchorInput>, allow_edits: bool) -> Result<DiscussionId, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        let anchor = anchor.map(|a| Anchor { excerpt: excerpt(&s, &a), path: a.path, side: a.side, start: a.start, end: a.end, outdated: false });
        let id = s.create_discussion(chunk, anchor, allow_edits);
        publish(app, &s);
        Ok(id)
    })
    .await
}

#[tauri::command]
pub async fn set_discussion_status(app: AppHandle, discussion: DiscussionId, status: DiscussionStatus) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.set_discussion_status(&discussion, status).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

/// Deletes a discussion (not one the AI is working on); see `Session::delete_discussion`.
#[tauri::command]
pub async fn delete_discussion(app: AppHandle, discussion: DiscussionId) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.delete_discussion(&discussion).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

/// Adds the reviewer's message (which reopens a resolved discussion) and, when asked, starts an AI job for it.
#[tauri::command]
pub async fn send_message(app: AppHandle, discussion: DiscussionId, body: String, mode: SendMode, allow_edits: Option<bool>) -> Result<Snapshot, CommandError> {
    let snap = off_main(&app, {
        let (discussion, body) = (discussion.clone(), body.clone());
        move |app, state| {
            let mut s = state.session()?;
            s.ensure_not_busy(&discussion).map_err(err)?;
            s.push_message(&discussion, Message::new(Author::Human, MessageKind::Text, body.trim())).map_err(err)?;
            s.set_discussion_status(&discussion, DiscussionStatus::Open).map_err(err)?;
            let t = s.discussion_mut(&discussion).map_err(err)?;
            if let Some(a) = allow_edits {
                t.allow_edits = a;
            }
            Ok(publish(app, &s))
        }
    })
    .await?;
    if mode == SendMode::Ask {
        spawn_discussion_job(app, discussion, body.trim().to_string());
    }
    Ok(snap)
}
