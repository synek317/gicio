use crate::command_error::CommandError;
use super::{JobKind, JobStatus, Jobs};
use crate::publish::publish;
use crate::state::AppState;
use gicio_core::ai::{self, AccessMode, AiConversation, TurnPrompt};
use gicio_core::review::{Author, Message, MessageKind};
use tauri::{AppHandle, Manager};

/// What the Chat tab asked for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChatRequest {
    Message { allow_edits: bool },
    Summary,
}

/// Runs a chat reply or a change summary in the background.
pub fn spawn_chat_job(app: AppHandle, req: ChatRequest, title: String) {
    let kind = if req == ChatRequest::Summary { JobKind::Summary } else { JobKind::Chat };
    let state = app.state::<AppState>();
    let job = state.jobs.add(&app, kind, title.clone(), None, JobStatus::Running);
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let extra = state.settings.instructions();
        let prepared = (|| -> Result<_, CommandError> {
            let mut s = state.session()?;
            let (prompt, mode) = match req {
                // A one-off: nobody follows a summary up.
                ChatRequest::Summary => {
                    s.summary_busy = true;
                    (TurnPrompt { full: ai::build_summary_prompt(&s, &extra, &state.settings.skip_filter()), follow_up: None }, AccessMode::ReadOnly)
                }
                ChatRequest::Message { allow_edits } => {
                    s.chat_busy = true;
                    let prompt = ai::build_chat_turn(&s, &extra, allow_edits);
                    if prompt.follow_up.is_none() {
                        // Starting afresh: the old conversation (another AI's, or a cleared chat's) is done.
                        s.state.chat_ai = None;
                    }
                    (prompt, if allow_edits { AccessMode::Edit } else { AccessMode::ReadOnly })
                }
            };
            s.touch();
            publish(&app, &s);
            Ok((s.state.backend.clone(), s.state.repo.clone(), prompt, mode))
        })();
        let (backend, repo, prompt, mode) = match prepared {
            Ok(p) => p,
            Err(e) => {
                return state.jobs.finish(&app, &job, &Err::<(), _>(e));
            }
        };
        // What the working tree looked like, to show (and undo) what this answer changed.
        let before = if mode == AccessMode::Edit { gicio_core::git::worktree_tree(&repo).ok() } else { None };
        let cancel = state.jobs.start(&app, &job);
        let answer = ai::run_conversation(&backend, &repo, &prompt, mode, Jobs::sink(&app, &job), Some(cancel)).await;
        let status = match &answer {
            Ok(_) => JobStatus::Done,
            Err(e) if e.to_string().contains("stopped") => JobStatus::Cancelled,
            Err(_) => JobStatus::Failed,
        };
        if let Ok(mut s) = state.session() {
            let (msg, session) = match answer {
                Ok(reply) => (Message::new(Author::Ai { backend: backend.label() }, MessageKind::Text, reply.text.trim()), reply.session),
                Err(e) => (Message::new(Author::System, MessageKind::Error, format!("{e:#}")), None),
            };
            match req {
                ChatRequest::Summary => {
                    s.summary_busy = false;
                    if msg.kind == MessageKind::Text {
                        s.state.summary = Some(msg);
                    } else {
                        s.state.chat.push(msg);
                    }
                }
                ChatRequest::Message { allow_edits } => {
                    s.chat_busy = false;
                    let answered = msg.kind == MessageKind::Text;
                    s.state.chat.push(msg);
                    if answered {
                        let seen = s.state.chat.len();
                        s.state.chat_ai = session.map(|id| AiConversation { engine: backend.engine.clone(), id, seen });
                    }
                    if allow_edits {
                        let short: String = title.chars().take(60).collect();
                        let _ = s.refresh(Some((None, format!("From chat: {short}"), None)));
                        if let Some(change) = s.record_change(before, &title, &backend.label(), None) {
                            let body = format!("Code changed in {}; added as a step at the end.", s.change_files(&change));
                            s.state.chat.push(Message::new(Author::System, MessageKind::CodeChanged, body).with_change(Some(change)));
                        }
                    }
                }
            }
            s.touch();
            publish(&app, &s);
        }
        state.jobs.set_status(&app, &job, status);
    });
}
