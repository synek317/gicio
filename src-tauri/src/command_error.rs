//! Errors as the window gets them: what gicio was doing, every cause down to the root one, and,
//! when a program failed, what ran, where, how it ended, what it printed and its activity entry.

use gicio_core::activity::{ActivityId, ProcessFailure};
use serde::Serialize;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    /// The outermost message: what gicio was doing when it failed.
    message: String,
    /// What led to it, outermost first; the last one is the root cause.
    causes: Vec<String>,
    process: Option<Box<ProcessDetails>>,
}

/// A program whose failure caused the error.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProcessDetails {
    command: String,
    dir: Option<PathBuf>,
    /// `exit code 1`, `could not start: …`.
    reason: String,
    /// The end of what it printed.
    output: Vec<String>,
    /// Its entry in the activity log.
    activity: ActivityId,
}

impl From<&ProcessFailure> for ProcessDetails {
    fn from(p: &ProcessFailure) -> Self {
        Self { command: p.command().to_string(), dir: p.dir().map(Into::into), reason: p.reason().to_string(), output: p.output().to_vec(), activity: p.journaled() }
    }
}

impl CommandError {
    fn plain(message: impl Into<String>) -> Self {
        Self { message: message.into(), causes: Vec::new(), process: None }
    }

    /// Whether the user stopped what failed (an AI call they cancelled).
    pub fn is_stop(&self) -> bool {
        self.to_string().contains("stopped")
    }
}

impl From<anyhow::Error> for CommandError {
    fn from(e: anyhow::Error) -> Self {
        Self::from(&e)
    }
}

impl From<&anyhow::Error> for CommandError {
    fn from(e: &anyhow::Error) -> Self {
        // A failed program's output goes into `process`; in the chain it is named by its headline.
        let mut texts: Vec<String> = Vec::new();
        for cause in e.chain() {
            let text = match cause.downcast_ref::<ProcessFailure>() {
                Some(p) => p.headline(),
                None => cause.to_string(),
            };
            if texts.last() != Some(&text) {
                texts.push(text);
            }
        }
        let process = e.chain().find_map(|c| c.downcast_ref::<ProcessFailure>()).map(|p| Box::new(ProcessDetails::from(p)));
        let mut texts = texts.into_iter();
        Self { message: texts.next().unwrap_or_default(), causes: texts.collect(), process }
    }
}

impl From<ProcessFailure> for CommandError {
    fn from(e: ProcessFailure) -> Self {
        anyhow::Error::new(e).into()
    }
}

impl From<String> for CommandError {
    fn from(message: String) -> Self {
        Self::plain(message)
    }
}

impl From<&str> for CommandError {
    fn from(message: &str) -> Self {
        Self::plain(message)
    }
}

impl From<tauri::Error> for CommandError {
    fn from(e: tauri::Error) -> Self {
        anyhow::Error::new(e).into()
    }
}

/// The whole chain on one line, as `{:#}` prints an `anyhow` error: for logs and job lines.
impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        for c in &self.causes {
            write!(f, ": {c}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    #[test]
    fn keeps_every_cause_of_a_chain() {
        // The root cause is whatever this platform says about a missing file.
        let missing = std::env::temp_dir().join("gicio-command-error-test-missing").join("file");
        let root = std::fs::read(&missing).unwrap_err();
        let root_text = root.to_string();
        let e = anyhow::Error::new(root).context(format!("cannot read {}", missing.display())).context("could not open the review");
        let c = CommandError::from(e);
        assert_eq!(c.message, "could not open the review");
        assert_eq!(c.causes, vec![format!("cannot read {}", missing.display()), root_text]);
        assert!(c.process.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn names_the_failed_program_and_points_at_its_activity_entry() {
        use gicio_core::activity::{output_sync, ActivityKind, Ran};
        let mut cmd = std::process::Command::new("/bin/sh");
        cmd.args(["-c", "echo command-error-test-output >&2; exit 4"]);
        let e = output_sync(ActivityKind::Shell, &mut cmd).and_then(Ran::success).context("could not check").unwrap_err();
        let c = CommandError::from(e);
        assert_eq!(c.message, "could not check");
        assert!(c.causes[0].ends_with("failed (exit code 4)"), "{:?}", c.causes);
        let p = c.process.unwrap();
        assert_eq!(p.reason, "exit code 4");
        assert_eq!(p.output, vec!["command-error-test-output"]);
        assert!(gicio_core::activity::entries().iter().any(|e| e.id == p.activity));
    }

    #[test]
    fn prints_the_chain_on_one_line() {
        let c = CommandError { message: "a".into(), causes: vec!["b".into(), "c".into()], process: None };
        assert_eq!(c.to_string(), "a: b: c");
    }
}
