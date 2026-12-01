use super::handle::describe;
use super::lines::tail_lines;
use super::{journal, ActivityId, ActivityKind, CommandLine, Outcome};
use std::fmt;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// A program gicio ran that did not succeed: what ran, where, how it ended and the end of what it
/// printed. As an error it says all of that, so the user sees why without opening a terminal.
#[derive(Debug)]
pub struct ProcessFailure(Box<Details>);

#[derive(Debug)]
struct Details {
    /// Its entry in the activity journal, once it has one (see [`ProcessFailure::journaled`]).
    activity: Mutex<Option<ActivityId>>,
    kind: ActivityKind,
    command: CommandLine,
    dir: Option<PathBuf>,
    /// How it ended: `exit code 128`, `could not start: No such file or directory (os error 2)`.
    reason: String,
    /// The end of its error output, or of its standard output when it wrote its errors there.
    output: Vec<String>,
    took: Duration,
}

impl ProcessFailure {
    pub(super) fn new(kind: ActivityKind, command: CommandLine, dir: Option<PathBuf>, reason: String, output: Vec<String>, took: Duration, activity: Option<ActivityId>) -> Self {
        Self(Box::new(Details { activity: Mutex::new(activity), kind, command, dir, reason, output, took }))
    }

    /// A run gicio followed itself (an AI call), told by what it printed.
    pub(crate) fn of_run(kind: ActivityKind, command: CommandLine, dir: Option<PathBuf>, status: std::process::ExitStatus, printed: &str, took: Duration, activity: ActivityId) -> Self {
        Self::new(kind, command, dir, describe(status), tail_lines(printed.as_bytes()), took, Some(activity))
    }

    pub fn command(&self) -> &CommandLine {
        &self.0.command
    }

    pub fn dir(&self) -> Option<&std::path::Path> {
        self.0.dir.as_deref()
    }

    pub fn reason(&self) -> &str {
        &self.0.reason
    }

    pub fn output(&self) -> &[String] {
        &self.0.output
    }

    /// Shows `output` as the end of what it printed, for a caller that followed its output itself
    /// (both streams, in the order they came).
    pub fn with_output(mut self, output: Vec<String>) -> Self {
        self.0.output = output;
        self
    }

    /// The command and how it ended, without its output.
    pub fn headline(&self) -> String {
        format!("{} failed ({})", self.0.command, self.0.reason)
    }

    /// Its journal entry. A fast local command is entered only when it fails in a way the user
    /// gets to see, which is now, so the error can point at it.
    pub fn journaled(&self) -> ActivityId {
        let mut slot = self.0.activity.lock().unwrap_or_else(|e| e.into_inner());
        *slot.get_or_insert_with(|| {
            let outcome = Outcome::Failed { reason: self.0.reason.clone() };
            journal::record(self.0.kind, self.0.command.clone(), self.0.dir.clone(), self.0.took.as_millis() as u64, outcome, self.0.output.clone())
        })
    }
}

impl fmt::Display for ProcessFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.headline())?;
        if !self.0.output.is_empty() {
            write!(f, ": {}", self.0.output.join("\n"))?;
        }
        Ok(())
    }
}

impl std::error::Error for ProcessFailure {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::activity::entries;
    use std::ffi::OsStr;

    fn failure(name: &str, activity: Option<ActivityId>) -> ProcessFailure {
        let command = CommandLine::new(OsStr::new(name), [OsStr::new("diff")]);
        ProcessFailure::new(ActivityKind::Git, command, None, "exit code 128".into(), vec!["fatal: bad revision".into()], Duration::from_millis(5), activity)
    }

    #[test]
    fn says_what_ran_how_it_ended_and_what_it_printed() {
        assert_eq!(failure("git", None).to_string(), "git diff failed (exit code 128): fatal: bad revision");
    }

    #[test]
    fn enters_itself_in_the_journal_once() {
        let f = failure("journaled-failure-test", None);
        let id = f.journaled();
        assert_eq!(f.journaled(), id);
        let e = entries().into_iter().find(|e| e.id == id).unwrap();
        assert_eq!(e.outcome, Outcome::Failed { reason: "exit code 128".into() });
        assert_eq!(e.output, vec!["fatal: bad revision"]);
        assert_eq!(entries().iter().filter(|e| e.command.as_str() == "journaled-failure-test diff").count(), 1);
    }
}
