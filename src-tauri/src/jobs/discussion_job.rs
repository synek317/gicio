use crate::command_error::CommandError;
use super::{JobId, JobKind, JobStatus, Jobs};
use crate::publish::{err, publish};
use crate::state::AppState;
use gicio_core::ai::{self, AccessMode, AiBackend, AiConversation, AiReply};
use gicio_core::domain::{DiscussionId, TreeId};
use gicio_core::review::{Author, Message, MessageKind};
use tauri::{AppHandle, Manager};

/// Runs the AI on a discussion's latest message in the background. It answers right away and puts
/// code changes right after the discussed step. A follow-up continues the CLI conversation that
/// answered before, so the AI gets only what is new.
pub fn spawn_discussion_job(app: AppHandle, discussion: DiscussionId, title: String) {
    let job = app.state::<AppState>().jobs.add(&app, JobKind::Ask, title.clone(), Some(discussion.to_string()), JobStatus::Running);
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let prepared = (|| -> Result<_, CommandError> {
            let mut s = state.session()?;
            let prompt = ai::build_ask_turn(&s, &discussion, &state.settings.instructions()).map_err(err)?;
            let t = s.discussion_mut(&discussion).map_err(err)?;
            t.busy = true;
            if prompt.follow_up.is_none() {
                // Starting afresh: the old conversation (another AI's, or one that missed messages) is done.
                t.ai = None;
            }
            let mode = if t.allow_edits { AccessMode::Edit } else { AccessMode::ReadOnly };
            publish(&app, &s);
            Ok((s.state.backend.clone(), s.state.repo.clone(), prompt, mode))
        })();
        let (backend, repo, prompt, mode) = match prepared {
            Ok(p) => p,
            Err(e) => return finish(&app, &discussion, &job, Err(e), &title, None),
        };
        // What the working tree looked like, to show (and undo) what this answer changed.
        let before = if mode == AccessMode::Edit { gicio_core::git::worktree_tree(&repo).ok() } else { None };
        let cancel = state.jobs.start(&app, &job);
        let answer = ai::run_conversation(&backend, &repo, &prompt, mode, Jobs::sink(&app, &job), Some(cancel)).await;
        finish(&app, &discussion, &job, answer.map_err(err).map(|a| (a, backend)), &title, before);
    });
}

fn finish(app: &AppHandle, discussion: &DiscussionId, job: &JobId, answer: Result<(AiReply, AiBackend), CommandError>, title: &str, before: Option<TreeId>) {
    let state = app.state::<AppState>();
    let status = match &answer {
        Ok(_) => JobStatus::Done,
        Err(e) if e.is_stop() => JobStatus::Cancelled,
        Err(_) => JobStatus::Failed,
    };
    if let Ok(mut s) = state.session() {
        match answer {
            Ok((reply, backend)) => {
                let _ = s.push_message(discussion, Message::new(Author::Ai { backend: backend.label() }, MessageKind::Text, reply.text.trim()));
                if let Ok(t) = s.discussion_mut(discussion) {
                    t.ai = reply.session.map(|id| AiConversation { engine: backend.engine, id, seen: t.messages.len() });
                }
            }
            Err(e) => {
                let _ = s.push_message(discussion, Message::new(Author::System, MessageKind::Error, e.to_string()));
            }
        }
        let after = s.discussion(discussion).ok().and_then(|t| t.chunk.clone());
        let short: String = title.chars().take(60).collect();
        if let Err(e) = s.refresh(Some((after, format!("Follow-up: {short}"), Some(discussion.clone())))) {
            let _ = s.push_message(discussion, Message::new(Author::System, MessageKind::Error, format!("refresh failed: {e:#}")));
        }
        let by = s.state.backend.label();
        if let Some(change) = s.record_change(before, title, &by, Some(discussion.clone())) {
            let body = format!("Code changed in {} (shown right after this step).", s.change_files(&change));
            let _ = s.push_message(discussion, Message::new(Author::System, MessageKind::CodeChanged, body).with_change(Some(change)));
        }
        if let Ok(t) = s.discussion_mut(discussion) {
            t.busy = false;
        }
        publish(app, &s);
    }
    state.jobs.set_status(app, job, status);
}
