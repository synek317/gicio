//! `gh api` and `glab api`: REST calls with the CLI's own sign-in, so gicio never handles tokens.

use super::super::{Forge, PullRequestUrl};
use crate::activity::{self, ActivityKind};
use crate::ai::{login_path, resolve_program};
use crate::process::sync_command;
use anyhow::{bail, Context, Result};
use serde::de::DeserializeOwned;
use std::io::Write;
use std::process::Stdio;

fn missing(forge: Forge) -> String {
    match forge {
        Forge::GitHub => "This needs the GitHub CLI: install gh (https://cli.github.com) and sign in with `gh auth login`.".into(),
        Forge::GitLab => "This needs the GitLab CLI: install glab (https://gitlab.com/gitlab-org/cli) and sign in with `glab auth login`.".into(),
    }
}

/// Runs `<cli> api --hostname <host> <args…>`, with `input` as the request body.
fn api(pr: &PullRequestUrl, args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>> {
    let forge = pr.forge();
    let program = resolve_program(forge.cli()).with_context(|| missing(forge))?;
    let mut cmd = sync_command(program);
    cmd.arg("api")
        .args(["--hostname", pr.host().as_str()])
        .args(args)
        .env("PATH", login_path())
        .env("GH_PROMPT_DISABLED", "1")
        .env("NO_COLOR", "1")
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = activity::run_sync(ActivityKind::Forge, &mut cmd, |c| {
        let mut child = c.spawn()?;
        if let Some(body) = input {
            child.stdin.take().ok_or_else(|| std::io::Error::other("no stdin"))?.write_all(body)?;
        }
        child.wait_with_output()
    })
    .with_context(|| format!("failed to run {}", forge.cli()))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let hint = if err.contains("auth login") || err.contains("401") || err.contains("not logged") { format!(" Sign in with `{} auth login`.", forge.cli()) } else { String::new() };
        bail!("{} api {}: {}{hint}", forge.cli(), args.last().unwrap_or(&""), err.trim());
    }
    Ok(out.stdout)
}

/// Every page of a list, concatenated (the CLIs print one JSON array per page).
pub fn get_all<T: DeserializeOwned>(pr: &PullRequestUrl, path: &str) -> Result<Vec<T>> {
    let out = api(pr, &["--paginate", path], None)?;
    concat_pages(&out).with_context(|| format!("unexpected answer from {}", pr.forge().cli()))
}

pub fn get<T: DeserializeOwned>(pr: &PullRequestUrl, path: &str) -> Result<T> {
    let out = api(pr, &[path], None)?;
    serde_json::from_slice(&out).with_context(|| format!("unexpected answer from {}", pr.forge().cli()))
}

pub fn post<T: DeserializeOwned>(pr: &PullRequestUrl, path: &str, body: &serde_json::Value) -> Result<T> {
    let out = api(pr, &["--method", "POST", "--input", "-", path], Some(&serde_json::to_vec(body)?))?;
    serde_json::from_slice(&out).with_context(|| format!("unexpected answer from {}", pr.forge().cli()))
}

fn concat_pages<T: DeserializeOwned>(out: &[u8]) -> Result<Vec<T>> {
    let mut all = Vec::new();
    for page in serde_json::Deserializer::from_slice(out).into_iter::<Vec<T>>() {
        all.extend(page?);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_pages_printed_one_after_another() {
        let got: Vec<u32> = concat_pages(b"[1,2]\n[3][]").unwrap();
        assert_eq!(got, vec![1, 2, 3]);
        assert!(concat_pages::<u32>(b"{}").is_err());
    }
}
