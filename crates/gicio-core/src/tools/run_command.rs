use super::ansi::strip_ansi;
use super::output_place::OutputPaths;
use super::output_scan::scan_output;
use super::{ProjectCommand, ToolDiagnostic};
use crate::activity::{self, ActivityKind, ProcessFailure};
use crate::ai::{login_path, Interrupted};
use crate::domain::{FilePath, RepoRoot};
use crate::process::async_command;
use anyhow::Result;
use std::collections::{HashSet, VecDeque};
use std::future::Future;
use std::sync::Mutex;

/// Lines of the output a failure shows.
const TAIL_LINES: usize = 40;

/// How a project command went.
#[derive(Debug)]
pub struct CommandRun {
    /// Problems its output locates in changed files.
    pub found: Vec<ToolDiagnostic>,
    /// Other places of the repository its output points at.
    pub outside: usize,
    /// Why it failed (exit code, the last lines it printed); `None` when it succeeded.
    pub failure: Option<ProcessFailure>,
}

/// Runs a command of the reviewer's in the repository's root and reads its output for problems in
/// the `changed` files. Each line it prints goes to `on_line`; `stop` ends it early.
pub async fn run_project_command(root: &RepoRoot, command: &ProjectCommand, changed: &HashSet<FilePath>, on_line: impl Fn(&str), stop: impl Future<Output = ()>) -> Result<CommandRun> {
    let mut cmd = shell(command.run.as_str());
    cmd.current_dir(root.path())
        .env("PATH", login_path())
        // Plain, English output that runs once, whatever the terminal and the system language.
        .env("CI", "1")
        .env("NO_COLOR", "1")
        .env("FORCE_COLOR", "0")
        .env("CARGO_TERM_COLOR", "never")
        .env("TERM", "dumb")
        .env("DOTNET_CLI_UI_LANGUAGE", "en")
        .env("DOTNET_NOLOGO", "1")
        .env("MSBUILDTERMINALLOGGER", "off");
    let tail = Mutex::new(VecDeque::new());
    let follow = |line: &str| {
        let line = strip_ansi(line);
        on_line(&line);
        if !line.trim().is_empty() {
            let mut t = tail.lock().unwrap();
            t.push_back(line.into_owned());
            if t.len() > TAIL_LINES {
                t.pop_front();
            }
        }
    };
    let ran = activity::output_streamed(ActivityKind::Tool, &mut cmd, follow, stop).await?;
    let Some(ran) = ran else { return Err(Interrupted::Stopped.into()) };
    let paths = OutputPaths::new(root, changed);
    let mut found = Vec::new();
    let mut outside = 0;
    for stream in [&ran.stdout, &ran.stderr] {
        let scanned = scan_output(&strip_ansi(&String::from_utf8_lossy(stream)), |p| paths.place(p));
        found.extend(scanned.found);
        outside += scanned.outside;
    }
    let tail = tail.into_inner().unwrap().into();
    Ok(CommandRun { found, outside, failure: ran.success().err().map(|f| f.with_output(tail)) })
}

#[cfg(unix)]
fn shell(line: &str) -> tokio::process::Command {
    let mut cmd = async_command("/bin/sh");
    cmd.args(["-c", line]);
    cmd
}

#[cfg(windows)]
fn shell(line: &str) -> tokio::process::Command {
    let mut cmd = async_command("cmd");
    cmd.args(["/C", line]);
    cmd
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::tools::{CommandName, ShellLine};

    #[tokio::test]
    async fn turns_a_failing_run_into_findings_in_changed_files() {
        let dir = std::env::temp_dir().join(format!("gicio-run-command-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::write(dir.join("a.rs"), "").unwrap();
        std::fs::write(dir.join("b.rs"), "").unwrap();
        let root = RepoRoot::new(dir.clone()).unwrap();
        let script = "printf '\\033[31ma.rs:3: boom\\033[0m\\n'; echo 'b.rs:1: elsewhere' >&2; exit 1";
        let command = ProjectCommand { name: CommandName::new("t").unwrap(), run: ShellLine::new(script).unwrap(), touches: Vec::new() };
        let changed: HashSet<FilePath> = [FilePath::new("a.rs").unwrap()].into();
        let lines = std::sync::Mutex::new(Vec::new());
        let run = run_project_command(&root, &command, &changed, |l| lines.lock().unwrap().push(l.to_string()), std::future::pending()).await.unwrap();
        assert_eq!(run.found.iter().map(|d| (d.path.as_str(), d.line, d.title.as_str())).collect::<Vec<_>>(), [("a.rs", 3, "boom")]);
        assert_eq!(run.outside, 1);
        let mut shown = run.failure.unwrap().output().to_vec();
        shown.sort();
        assert_eq!(shown, ["a.rs:3: boom", "b.rs:1: elsewhere"]);
        assert!(lines.lock().unwrap().contains(&"a.rs:3: boom".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
