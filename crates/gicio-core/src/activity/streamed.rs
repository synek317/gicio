//! A program whose output is passed on line by line while it runs, and which can be stopped.

use super::{Activity, ActivityKind, ProcessFailure, Ran};
use crate::process::kill_tree;
use std::future::Future;
use std::process::{Output, Stdio};
use std::time::Instant;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};

/// Runs `cmd` like [`super::output_async`], giving each line it prints to `on_line` as it comes.
/// `None` when `stop` ended it first: the program and everything it started are killed.
pub async fn output_streamed(kind: ActivityKind, cmd: &mut tokio::process::Command, on_line: impl Fn(&str), stop: impl Future<Output = ()>) -> Result<Option<Ran>, ProcessFailure> {
    #[cfg(unix)]
    cmd.process_group(0);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
    let act = Activity::of_tokio(kind, cmd);
    let id = act.id();
    let start = Instant::now();
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let out = Err(e);
            act.finished(&out);
            return Ran::of(kind, cmd.as_std(), out, start.elapsed(), Some(id)).map(Some);
        }
    };
    let pid = child.id();
    let mut out = lines(child.stdout.take());
    let mut err = lines(child.stderr.take());
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let (mut out_open, mut err_open) = (true, true);
    tokio::pin!(stop);
    let ended = loop {
        if !out_open && !err_open {
            break child.wait().await;
        }
        tokio::select! {
            l = next(&mut out), if out_open => out_open = keep(l, &mut stdout, &on_line),
            l = next(&mut err), if err_open => err_open = keep(l, &mut stderr, &on_line),
            _ = &mut stop => {
                if let Some(pid) = pid {
                    kill_tree(pid);
                }
                act.interrupted();
                return Ok(None);
            }
        }
    };
    let result = ended.map(|status| Output { status, stdout, stderr });
    act.finished(&result);
    Ran::of(kind, cmd.as_std(), result, start.elapsed(), Some(id)).map(Some)
}

type Lines = Option<tokio::io::Split<BufReader<Box<dyn AsyncRead + Unpin + Send>>>>;

fn lines(pipe: Option<impl AsyncRead + Unpin + Send + 'static>) -> Lines {
    pipe.map(|p| BufReader::new(Box::new(p) as Box<dyn AsyncRead + Unpin + Send>).split(b'\n'))
}

async fn next(lines: &mut Lines) -> Option<Vec<u8>> {
    match lines {
        Some(l) => l.next_segment().await.ok().flatten(),
        None => None,
    }
}

/// Keeps a line and passes it on; false once the pipe is closed.
fn keep(line: Option<Vec<u8>>, into: &mut Vec<u8>, on_line: &impl Fn(&str)) -> bool {
    let Some(line) = line else { return false };
    on_line(String::from_utf8_lossy(&line).trim_end_matches('\r'));
    into.extend_from_slice(&line);
    into.push(b'\n');
    true
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::time::Duration;

    fn sh(script: &str) -> tokio::process::Command {
        let mut cmd = tokio::process::Command::new("/bin/sh");
        cmd.args(["-c", script]);
        cmd
    }

    #[tokio::test]
    async fn passes_lines_on_and_keeps_both_outputs() {
        let seen = Mutex::new(Vec::new());
        let ran = output_streamed(ActivityKind::Tool, &mut sh("echo one; echo two >&2; exit 3"), |l| seen.lock().unwrap().push(l.to_string()), std::future::pending()).await.unwrap().unwrap();
        assert_eq!((ran.stdout.as_slice(), ran.stderr.as_slice()), (&b"one\n"[..], &b"two\n"[..]));
        let mut seen = seen.into_inner().unwrap();
        seen.sort();
        assert_eq!(seen, ["one", "two"]);
        assert!(ran.success().unwrap_err().to_string().contains("exit code 3"));
    }

    #[tokio::test]
    async fn stopping_kills_what_the_shell_started() {
        // A sleep no other test starts, followed by a command so the shell does not `exec` it.
        let marker = format!("sleep 30.{}", std::process::id());
        let stop = tokio::time::sleep(Duration::from_millis(300));
        let ran = output_streamed(ActivityKind::Tool, &mut sh(&format!("{marker}; echo never")), |_| {}, stop).await.unwrap();
        assert!(ran.is_none());
        tokio::time::sleep(Duration::from_millis(200)).await;
        let left = std::process::Command::new("pgrep").args(["-f", &marker]).output().unwrap();
        assert!(left.stdout.is_empty(), "still running: {}", String::from_utf8_lossy(&left.stdout));
    }
}
