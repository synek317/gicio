use super::lines::shown_lines;
use super::handle::describe;
use super::{ActivityId, ActivityKind, CommandLine, ProcessFailure};
use std::io;
use std::ops::Deref;
use std::process::Output;
use std::time::Duration;

/// What a program gave once it ended, whether it succeeded or not. Reads as its [`Output`]; a
/// caller that needs it to succeed asks [`Ran::success`] and gets an error that says why not.
#[derive(Debug)]
pub struct Ran {
    output: Output,
    failure: Option<ProcessFailure>,
}

impl Ran {
    /// What `output()` or `wait_with_output()` gave for `cmd`: a program that could not start is
    /// an error right away, one that ran keeps its failure for [`Ran::success`].
    pub(super) fn of(kind: ActivityKind, cmd: &std::process::Command, result: io::Result<Output>, took: Duration, activity: Option<ActivityId>) -> Result<Self, ProcessFailure> {
        let fail = |reason: String, output: Vec<String>| ProcessFailure::new(kind, CommandLine::of_std(cmd), cmd.get_current_dir().map(Into::into), reason, output, took, activity);
        match result {
            Ok(output) if output.status.success() => Ok(Self { output, failure: None }),
            Ok(output) => {
                let failure = fail(describe(output.status), shown_lines(&output));
                Ok(Self { output, failure: Some(failure) })
            }
            Err(e) => Err(fail(format!("could not start: {e}"), Vec::new())),
        }
    }

    /// The output of a run that succeeded; a failed run becomes an error naming the command, how
    /// it ended and the end of what it printed.
    pub fn success(self) -> Result<Output, ProcessFailure> {
        match self.failure {
            None => Ok(self.output),
            Some(f) => Err(f),
        }
    }

    pub fn into_output(self) -> Output {
        self.output
    }
}

impl Deref for Ran {
    type Target = Output;
    fn deref(&self) -> &Output {
        &self.output
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn ran(script: &str) -> Result<Ran, ProcessFailure> {
        let mut cmd = std::process::Command::new("/bin/sh");
        cmd.args(["-c", script]);
        let out = cmd.output();
        Ran::of(ActivityKind::Shell, &cmd, out, Duration::ZERO, None)
    }

    #[test]
    fn a_success_gives_its_output() {
        assert_eq!(ran("echo hi").unwrap().success().unwrap().stdout, b"hi\n");
    }

    #[test]
    fn a_failure_keeps_its_output_and_says_why() {
        let r = ran("echo out; echo bad >&2; exit 2").unwrap();
        assert_eq!(r.stdout, b"out\n");
        let e = r.success().unwrap_err();
        assert!(e.to_string().ends_with("failed (exit code 2): bad"), "{e}");
    }

    #[test]
    fn a_program_that_cannot_start_is_an_error() {
        let mut cmd = std::process::Command::new("/no/such/program-ran-test");
        let out = cmd.output();
        let e = Ran::of(ActivityKind::Tool, &cmd, out, Duration::ZERO, None).unwrap_err();
        assert!(e.to_string().starts_with("program-ran-test failed (could not start: "), "{e}");
    }
}
