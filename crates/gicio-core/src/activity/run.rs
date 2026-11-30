//! `output()` of a command, entered in the journal.

use super::lines::shown_lines;
use super::{journal, Activity, ActivityKind, CommandLine, Outcome, ProcessFailure, Ran};
use super::handle::describe;
use std::io;
use std::process::Output;
use std::time::{Duration, Instant};

pub fn output_sync(kind: ActivityKind, cmd: &mut std::process::Command) -> Result<Ran, ProcessFailure> {
    run_sync(kind, cmd, |c| c.output())
}

/// `run` starts `cmd` its own way (e.g. to write to its stdin) and waits for its output.
pub fn run_sync(kind: ActivityKind, cmd: &mut std::process::Command, run: impl FnOnce(&mut std::process::Command) -> io::Result<Output>) -> Result<Ran, ProcessFailure> {
    let act = Activity::of_std(kind, cmd);
    let id = act.id();
    let start = Instant::now();
    let out = run(cmd);
    act.finished(&out);
    Ran::of(kind, cmd, out, start.elapsed(), Some(id))
}

pub async fn output_async(kind: ActivityKind, cmd: &mut tokio::process::Command) -> Result<Ran, ProcessFailure> {
    let act = Activity::of_tokio(kind, cmd);
    let id = act.id();
    let start = Instant::now();
    let out = cmd.output().await;
    act.finished(&out);
    Ran::of(kind, cmd.as_std(), out, start.elapsed(), Some(id))
}

/// For commands run all the time (local git): entered only when one took at least `threshold`,
/// once it ended, so the journal shows what is slow without filling up with what is not. A fast
/// one that fails is entered later, if its failure reaches the user ([`ProcessFailure::journaled`]).
pub fn output_sync_if_slow(kind: ActivityKind, cmd: &mut std::process::Command, threshold: Duration) -> Result<Ran, ProcessFailure> {
    run_sync_if_slow(kind, cmd, threshold, |c| c.output())
}

/// [`output_sync_if_slow`], with `run` starting `cmd` its own way.
pub fn run_sync_if_slow(kind: ActivityKind, cmd: &mut std::process::Command, threshold: Duration, run: impl FnOnce(&mut std::process::Command) -> io::Result<Output>) -> Result<Ran, ProcessFailure> {
    let start = Instant::now();
    let out = run(cmd);
    let took = start.elapsed();
    let activity = (took >= threshold).then(|| {
        let (outcome, lines) = match &out {
            Ok(o) if o.status.success() => (Outcome::Succeeded, Vec::new()),
            Ok(o) => (Outcome::Failed { reason: describe(o.status) }, shown_lines(o)),
            Err(e) => (Outcome::Failed { reason: format!("could not start: {e}") }, Vec::new()),
        };
        journal::record(kind, CommandLine::of_std(cmd), cmd.get_current_dir().map(Into::into), took.as_millis() as u64, outcome, lines)
    });
    Ran::of(kind, cmd, out, took, activity)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::activity::entries;

    #[test]
    fn enters_a_failed_command_with_its_error_output() {
        let mut cmd = std::process::Command::new("/bin/sh");
        cmd.args(["-c", "echo output-sync-test-error >&2; exit 3"]);
        let out = output_sync(ActivityKind::Shell, &mut cmd).unwrap();
        assert_eq!(out.status.code(), Some(3));
        let e = entries().into_iter().rev().find(|e| e.output.iter().any(|l| l == "output-sync-test-error")).unwrap();
        assert_eq!(e.outcome, Outcome::Failed { reason: "exit code 3".into() });
    }

    #[test]
    fn skips_fast_commands_when_only_slow_ones_count() {
        let mut cmd = std::process::Command::new("/bin/sh");
        cmd.args(["-c", "true # fast-if-slow-test"]);
        output_sync_if_slow(ActivityKind::Git, &mut cmd, Duration::from_secs(60)).unwrap();
        assert!(!entries().iter().any(|e| e.command.as_str().contains("fast-if-slow-test")));
    }
}
