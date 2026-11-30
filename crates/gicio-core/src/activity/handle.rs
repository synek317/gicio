use super::lines::tail_lines;
use super::{journal, ActivityId, ActivityKind, CommandLine, Outcome};
use std::fmt::Display;
use std::io;
use std::path::Path;
use std::process::{ExitStatus, Output};

/// One program run, entered in the journal while it goes. Dropped without an ending (an early
/// return, a cancelled future), it is marked interrupted.
pub struct Activity {
    id: ActivityId,
    ended: bool,
}

impl Activity {
    pub fn start(kind: ActivityKind, command: CommandLine, dir: Option<&Path>) -> Self {
        Self { id: journal::begin(kind, command, dir.map(Path::to_path_buf)), ended: false }
    }

    /// For `std` commands, about to be started.
    pub fn of_std(kind: ActivityKind, cmd: &std::process::Command) -> Self {
        Self::start(kind, CommandLine::of_std(cmd), cmd.get_current_dir())
    }

    /// For tokio commands, about to be started.
    pub fn of_tokio(kind: ActivityKind, cmd: &tokio::process::Command) -> Self {
        Self::of_std(kind, cmd.as_std())
    }

    /// A line the program printed.
    pub fn output(&self, line: &str) {
        journal::append(self.id, line);
    }

    pub fn succeeded(self) {
        self.end(Outcome::Succeeded);
    }

    pub fn failed(self, reason: impl Display) {
        self.end(Outcome::Failed { reason: reason.to_string() });
    }

    pub fn interrupted(self) {
        self.end(Outcome::Interrupted);
    }

    /// Ends by the exit status.
    pub fn exited(self, status: ExitStatus) {
        if status.success() { self.succeeded() } else { self.failed(describe(status)) }
    }

    /// Ends by what `output()` or `wait_with_output()` gave; a failure keeps the end of the
    /// error output (or of the standard output, when the program wrote its errors there).
    pub fn finished(self, result: &io::Result<Output>) {
        match result {
            Ok(out) if out.status.success() => self.succeeded(),
            Ok(out) => {
                let shown = if out.stderr.iter().all(u8::is_ascii_whitespace) { &out.stdout } else { &out.stderr };
                for line in tail_lines(shown) {
                    self.output(&line);
                }
                self.failed(describe(out.status));
            }
            Err(e) => self.failed(format!("could not start: {e}")),
        }
    }

    fn end(mut self, outcome: Outcome) {
        self.ended = true;
        journal::end(self.id, outcome);
    }
}

impl Drop for Activity {
    fn drop(&mut self) {
        if !self.ended {
            journal::end(self.id, Outcome::Interrupted);
        }
    }
}

pub(super) fn describe(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exit code {code}"),
        None => status.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    fn last(name: &str) -> super::super::ActivityEntry {
        journal::entries().into_iter().rev().find(|e| e.command.as_str() == name).unwrap()
    }

    #[test]
    fn a_dropped_run_counts_as_interrupted() {
        drop(Activity::start(ActivityKind::Ai, CommandLine::new(OsStr::new("dropped-handle-test"), []), None));
        assert_eq!(last("dropped-handle-test").outcome, Outcome::Interrupted);
    }

    #[test]
    fn a_run_that_could_not_start_says_why() {
        let act = Activity::start(ActivityKind::Tool, CommandLine::new(OsStr::new("missing-handle-test"), []), None);
        act.finished(&Err(io::Error::new(io::ErrorKind::NotFound, "no such file")));
        assert_eq!(last("missing-handle-test").outcome, Outcome::Failed { reason: "could not start: no such file".into() });
    }
}
