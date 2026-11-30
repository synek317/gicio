use super::{ActivityKind, CommandLine};
use serde::Serialize;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Identifies one run of a program in the journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct ActivityId(u64);

impl ActivityId {
    pub(super) fn new(n: u64) -> Self {
        Self(n)
    }
}

/// Milliseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct UnixMillis(u64);

impl UnixMillis {
    pub fn now() -> Self {
        Self(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0))
    }

    pub fn as_millis(self) -> u64 {
        self.0
    }

    pub(super) fn earlier_by(self, ms: u64) -> Self {
        Self(self.0.saturating_sub(ms))
    }
}

/// How a run ended, or that it still runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Outcome {
    Running,
    Succeeded,
    Failed { reason: String },
    /// Stopped before it finished: cancelled, timed out on gicio's side, or the caller gave up.
    Interrupted,
}

/// One run of a background program.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEntry {
    pub id: ActivityId,
    pub kind: ActivityKind,
    pub command: CommandLine,
    pub dir: Option<PathBuf>,
    pub started: UnixMillis,
    pub ended: Option<UnixMillis>,
    pub outcome: Outcome,
    /// What the program printed that is worth showing: live lines of an AI call, the end of the
    /// error output of a failed run.
    pub output: Vec<String>,
    /// Earlier lines dropped to keep the journal small.
    pub omitted_lines: usize,
}
