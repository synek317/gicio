use super::run::{run_turn, AiReply};
use super::{AccessMode, AiBackend, AiSessionId, CliSession, Interrupted, LogSink, TurnPrompt};
use crate::domain::RepoRoot;
use anyhow::Result;
use tokio::sync::oneshot;

/// One turn of a discussion: continues the CLI conversation that answered before, sending only what
/// is new, or starts one with the whole context. When the conversation cannot be continued (the CLI
/// lost it, or its context is full), the turn starts afresh.
pub async fn run_conversation(backend: &AiBackend, repo: &RepoRoot, prompt: &TurnPrompt, mode: AccessMode, log: LogSink, cancel: Option<oneshot::Receiver<()>>) -> Result<AiReply> {
    let mut cancel = cancel;
    if let Some(follow_up) = &prompt.follow_up {
        log("↻ continuing the earlier conversation".into());
        match run_turn(backend, repo, &follow_up.prompt, mode, CliSession::Resume(&follow_up.session), &log, None, cancel.as_mut()).await {
            Ok(reply) => return Ok(reply),
            Err(e) if Interrupted::of(&e).is_some() => return Err(e),
            Err(e) => log(format!("↻ could not continue it ({e}); starting afresh with the whole context")),
        }
    }
    let fresh = AiSessionId::generate();
    run_turn(backend, repo, &prompt.full, mode, CliSession::Start(&fresh), &log, None, cancel.as_mut()).await
}
