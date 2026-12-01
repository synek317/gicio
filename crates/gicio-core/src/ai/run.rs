use super::codex_session::parse_codex_session_line;
use super::command::{prepare, Output, SessionOut};
use super::events::{parse_claude, ClaudeEvent};
use super::{AccessMode, AiBackend, AiSessionId, CliSession, Interrupted};
use crate::activity::{Activity, ActivityKind, CommandLine, ProcessFailure};
use crate::domain::RepoRoot;
use anyhow::{anyhow, Context, Result};
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, oneshot};

const TIMEOUT: Duration = Duration::from_secs(45 * 60);

/// Receives live activity lines from a running AI call.
pub type LogSink = Box<dyn Fn(String) + Send + Sync>;

/// Receives the answer of a running AI call piece by piece, as it is written.
pub type TextSink = Box<dyn Fn(&str) + Send + Sync>;

/// Runs one non-interactive AI turn in the repository and returns its final message.
pub async fn run(backend: &AiBackend, repo: &RepoRoot, prompt: &str, mode: AccessMode) -> Result<String> {
    run_streaming(backend, repo, prompt, mode, Box::new(|_| {}), None).await
}

/// Like [`run`], reporting activity to `log` and stopping early when `cancel` fires.
pub async fn run_streaming(backend: &AiBackend, repo: &RepoRoot, prompt: &str, mode: AccessMode, log: LogSink, cancel: Option<oneshot::Receiver<()>>) -> Result<String> {
    run_with_text(backend, repo, prompt, mode, log, None, cancel).await
}

/// Like [`run_streaming`], also handing the answer to `text` while it is written: from Claude, and from
/// CLIs that print their answer to stdout. Others (Codex) give it only at the end, as the return value.
pub async fn run_with_text(backend: &AiBackend, repo: &RepoRoot, prompt: &str, mode: AccessMode, log: LogSink, text: Option<TextSink>, cancel: Option<oneshot::Receiver<()>>) -> Result<String> {
    let mut cancel = cancel;
    let reply = run_turn(backend, repo, prompt, mode, CliSession::OneOff, &log, text.as_ref(), cancel.as_mut()).await?;
    Ok(reply.text)
}

/// The final message of an AI call, and the CLI conversation it is part of (when it can be continued).
pub struct AiReply {
    pub text: String,
    pub session: Option<AiSessionId>,
}

/// One AI call within `session`. Fails with [`Interrupted`] when stopped or out of time.
#[allow(clippy::too_many_arguments)]
pub(super) async fn run_turn(backend: &AiBackend, repo: &RepoRoot, prompt: &str, mode: AccessMode, session: CliSession<'_>, log: &LogSink, text: Option<&TextSink>, cancel: Option<&mut oneshot::Receiver<()>>) -> Result<AiReply> {
    let prepared = prepare(backend, repo, prompt, mode, text.is_some(), session)?;
    let printed_session = matches!(prepared.session, SessionOut::Printed);
    let mut session = match prepared.session {
        SessionOut::Known(id) => Some(id),
        SessionOut::Untracked | SessionOut::Printed => None,
    };
    let mut cmd = prepared.cmd;
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    let act = Activity::of_tokio(ActivityKind::Ai, &cmd);
    let activity = act.id();
    let command = CommandLine::of_tokio(&cmd);
    let dir = cmd.as_std().get_current_dir().map(Into::into);
    let started = Instant::now();
    // A failed call names what ran and what it printed, and points at its activity entry.
    let failed = |status: std::process::ExitStatus, printed: &str| {
        anyhow::Error::new(ProcessFailure::of_run(ActivityKind::Ai, command.clone(), dir.clone(), status, printed, started.elapsed(), activity)).context(format!("{} failed", backend.label()))
    };
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(e) => {
            act.failed(format!("could not start: {e}"));
            return Err(e).with_context(|| format!("failed to start {}", backend.label()));
        }
    };
    // What the call reports goes to the activity journal as well.
    let say = |line: String| {
        act.output(&line);
        log(line);
    };
    let mut stdin = child.stdin.take().context("no stdin")?;
    if let Some(p) = prepared.stdin {
        stdin.write_all(p.as_bytes()).await?;
    }
    drop(stdin);

    let (tx, mut rx) = mpsc::unbounded_channel::<(bool, String)>();
    let out = BufReader::new(child.stdout.take().context("no stdout")?);
    let err = BufReader::new(child.stderr.take().context("no stderr")?);
    for (is_err, reader) in [(false, Box::new(out) as Box<dyn tokio::io::AsyncBufRead + Unpin + Send>), (true, Box::new(err))] {
        let tx = tx.clone();
        tokio::spawn(async move {
            let mut lines = reader.lines();
            while let Ok(Some(l)) = lines.next_line().await {
                let _ = tx.send((is_err, l));
            }
        });
    }
    drop(tx);

    let claude = matches!(prepared.output, Output::ClaudeStream);
    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut result: Option<Result<String, String>> = None;
    let mut cancel = cancel;
    let deadline = tokio::time::sleep(TIMEOUT);
    tokio::pin!(deadline);

    loop {
        tokio::select! {
            line = rx.recv() => {
                let Some((is_err, line)) = line else { break };
                if is_err {
                    if printed_session && session.is_none() {
                        session = parse_codex_session_line(&line);
                    }
                    stderr.push_str(&line);
                    stderr.push('\n');
                    if !line.trim().is_empty() {
                        if claude { act.output(&line) } else { say(line) }
                    }
                } else if claude {
                    match parse_claude(&line) {
                        ClaudeEvent::Log(l) => say(l),
                        ClaudeEvent::Text(t) => if let Some(f) = &text { f(&t) },
                        ClaudeEvent::Result(r) => result = Some(r),
                        ClaudeEvent::Nothing => {}
                    }
                } else {
                    stdout.push_str(&line);
                    stdout.push('\n');
                    if let Some(f) = &text {
                        f(&line);
                        f("\n");
                    }
                    if !line.trim().is_empty() { say(line); }
                }
            }
            _ = async { match cancel.as_mut() { Some(c) => { let _ = c.await; } None => std::future::pending::<()>().await } } => {
                let _ = child.kill().await;
                act.interrupted();
                return Err(Interrupted::Stopped.into());
            }
            _ = &mut deadline => {
                let _ = child.kill().await;
                act.failed("timed out");
                return Err(Interrupted::TimedOut.into());
            }
        }
    }
    let status = child.wait().await?;
    act.exited(status);

    let text = match prepared.output {
        Output::ClaudeStream => match result {
            Some(Ok(text)) => Ok(text),
            // Claude says why it could not start (an unknown session to resume) only on stderr.
            Some(Err(e)) if e.trim().is_empty() => Err(failed(status, &stderr)),
            Some(Err(e)) => Err(anyhow!("claude error: {e}")),
            None => Err(failed(status, &stderr)),
        },
        Output::LastMessageFile(file) => {
            let msg = std::fs::read_to_string(&file).unwrap_or_default();
            let _ = std::fs::remove_file(&file);
            match (msg.trim().is_empty(), status.success()) {
                (true, false) => Err(failed(status, &stderr)),
                (true, true) => Ok(stdout),
                (false, _) => Ok(msg),
            }
        }
        Output::Stdout => {
            if !status.success() {
                let out = if stderr.trim().is_empty() { &stdout } else { &stderr };
                if out.contains("No authentication information found") {
                    let path = super::resolve_program("copilot").map(|p| p.display().to_string()).unwrap_or_else(|| "copilot".into());
                    Err(failed(status, out).context(format!("GitHub Copilot CLI is not signed in. In a terminal, run `{path}` once and type /login (it remembers the login).")))
                } else {
                    Err(failed(status, out))
                }
            } else {
                Ok(stdout)
            }
        }
    }?;
    Ok(AiReply { text, session })
}
