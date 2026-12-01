use super::programs::{login_path, resolve_program};
use super::{AccessMode, AiBackend, AiSessionId, CliSession, Engine};
use crate::domain::RepoRoot;
use anyhow::{anyhow, bail, Result};
use crate::process::async_command;
use std::path::PathBuf;
use tokio::process::Command;

const CLAUDE_READ_TOOLS: &[&str] = &["Read", "Grep", "Glob", "LS", "Skill"];
const CLAUDE_EDIT_TOOLS: &[&str] = &[
    "Read", "Grep", "Glob", "LS", "Skill", "Edit", "MultiEdit", "Write",
    "Bash(cargo check:*)", "Bash(cargo build:*)", "Bash(cargo test:*)", "Bash(cargo clippy:*)",
    "Bash(dotnet build:*)", "Bash(dotnet test:*)", "Bash(git diff:*)", "Bash(git status:*)",
];

/// How a CLI reports its result.
pub enum Output {
    /// Claude `stream-json` events on stdout.
    ClaudeStream,
    /// The final message lands in a file (codex `--output-last-message`).
    LastMessageFile(PathBuf),
    /// All of stdout is the answer.
    Stdout,
}

/// Where the id of the call's CLI conversation comes from.
pub enum SessionOut {
    /// A one-off call, or a CLI that cannot continue conversations.
    Untracked,
    /// Chosen by us or resumed.
    Known(AiSessionId),
    /// Printed by the CLI to stderr (Codex starting a new session).
    Printed,
}

pub struct Prepared {
    pub cmd: Command,
    pub stdin: Option<String>,
    pub output: Output,
    pub session: SessionOut,
}

fn program(name: &str) -> Result<Command> {
    let path = resolve_program(name).ok_or_else(|| anyhow!("`{name}` not found on PATH (set GICIO_{}_BIN to override)", name.to_uppercase()))?;
    let mut cmd = async_command(path);
    cmd.env("PATH", login_path());
    Ok(cmd)
}

fn temp_file(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    std::env::temp_dir().join(format!("gicio-{tag}-{}-{nanos}.txt", std::process::id()))
}

/// `command` run by the system shell.
#[cfg(not(windows))]
fn shell(command: &str) -> Command {
    let mut c = async_command("/bin/sh");
    c.arg("-c").arg(command);
    c
}

/// `command` run by the system shell. Passed raw: cmd.exe does its own parsing, not the C runtime's.
#[cfg(windows)]
fn shell(command: &str) -> Command {
    let mut c = async_command("cmd.exe");
    c.arg("/d").arg("/s").arg("/c").raw_arg(format!("\"{command}\""));
    c
}

/// For CLIs that let us choose the id of a new conversation (`--session-id`); `resume` adds the
/// arguments that continue one.
fn chosen_session(c: &mut Command, session: CliSession, resume: impl FnOnce(&mut Command, &AiSessionId)) -> SessionOut {
    match session {
        CliSession::OneOff => SessionOut::Untracked,
        CliSession::Start(id) => {
            c.args(["--session-id", id.as_str()]);
            SessionOut::Known(id.clone())
        }
        CliSession::Resume(id) => {
            resume(c, id);
            SessionOut::Known(id.clone())
        }
    }
}

/// Builds the CLI invocation for one non-interactive AI turn. With `partial`, a CLI that can is asked
/// to report its answer while writing it.
pub fn prepare(backend: &AiBackend, repo: &RepoRoot, prompt: &str, mode: AccessMode, partial: bool, session: CliSession) -> Result<Prepared> {
    let model = backend.model.as_ref().map(|m| m.as_str());
    let edit = mode == AccessMode::Edit;
    let mut prepared = match &backend.engine {
        Engine::Claude => {
            let mut c = program("claude")?;
            c.args(["-p", "--output-format", "stream-json", "--verbose"]);
            if partial {
                c.arg("--include-partial-messages");
            }
            let session = chosen_session(&mut c, session, |c, id| {
                c.args(["--resume", id.as_str()]);
            });
            if let Some(m) = model {
                c.args(["--model", m]);
            }
            if let Some(e) = backend.effort {
                c.args(["--effort", e.claude()]);
            }
            if edit {
                c.args(["--permission-mode", "acceptEdits"]);
                c.arg("--allowedTools").args(CLAUDE_EDIT_TOOLS);
            } else {
                c.arg("--allowedTools").args(CLAUDE_READ_TOOLS);
                c.arg("--disallowedTools").args(["Edit", "MultiEdit", "Write", "NotebookEdit", "Bash"]);
            }
            Prepared { cmd: c, stdin: Some(prompt.to_string()), output: Output::ClaudeStream, session }
        }
        Engine::Codex => {
            let mut c = program("codex")?;
            let out = temp_file("codex");
            let sandbox = if edit { "workspace-write" } else { "read-only" };
            c.arg("exec");
            // `exec resume` takes neither `--color` nor `--sandbox`; the sandbox is set as config there.
            let session = match session {
                CliSession::Resume(id) => {
                    c.args(["resume", id.as_str()]);
                    c.args(["-c", &format!("sandbox_mode=\"{sandbox}\"")]);
                    SessionOut::Known(id.clone())
                }
                start_or_one_off => {
                    c.args(["--color", "never", "--sandbox", sandbox]);
                    if matches!(start_or_one_off, CliSession::Start(_)) { SessionOut::Printed } else { SessionOut::Untracked }
                }
            };
            c.arg("--skip-git-repo-check");
            c.arg("--output-last-message").arg(&out);
            if let Some(m) = model {
                c.args(["--model", m]);
            }
            if let Some(e) = backend.effort {
                c.args(["-c", &format!("model_reasoning_effort=\"{}\"", e.codex())]);
            }
            c.arg("-");
            Prepared { cmd: c, stdin: Some(prompt.to_string()), output: Output::LastMessageFile(out), session }
        }
        Engine::Copilot => {
            let mut c = program("copilot")?;
            c.args(["-s", "--no-color"]).arg("-p").arg(prompt);
            // `--session-id` with a missing id would quietly start a new conversation; `--resume` fails instead.
            let session = chosen_session(&mut c, session, |c, id| {
                c.arg(format!("--resume={id}"));
            });
            if let Some(m) = model {
                c.args(["--model", m]);
            }
            if let Some(e) = backend.effort() {
                c.args(["--reasoning-effort", e.copilot()]);
            }
            c.arg("--allow-all-tools");
            if !edit {
                c.args(["--deny-tool", "write", "--deny-tool", "shell"]);
            }
            Prepared { cmd: c, stdin: None, output: Output::Stdout, session }
        }
        Engine::Custom { command } => {
            let mut c = shell(command.as_str());
            c.env("PATH", login_path());
            c.env("GICIO_MODE", if edit { "edit" } else { "read-only" });
            if let Some(m) = model {
                c.env("GICIO_MODEL", m);
            }
            Prepared { cmd: c, stdin: Some(prompt.to_string()), output: Output::Stdout, session: SessionOut::Untracked }
        }
        Engine::NoAi => bail!("This review runs without AI. Choose an AI in the review settings to use it."),
    };
    prepared.cmd.current_dir(repo.path());
    Ok(prepared)
}
