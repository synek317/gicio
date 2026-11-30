//! Whether a request is still open, from the forge's own CLI (`gh`, `glab`) when it is installed
//! and signed in: a merged or closed request is done with, and so is what gicio keeps for it.

use super::{Forge, PullRequestUrl};
use crate::activity::{self, ActivityKind};
use crate::ai::{login_path, resolve_program};
use crate::process::sync_command;
use serde::{Deserialize, Serialize};
use std::process::Stdio;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RequestState {
    Open,
    Merged,
    Closed,
}

impl RequestState {
    /// `None` without the forge's CLI, or when it cannot tell (signed out, no such request).
    pub fn fetch(pr: &PullRequestUrl) -> Option<Self> {
        let cli = resolve_program(pr.forge().cli())?;
        let (url, number, project) = (pr.to_string(), pr.number().to_string(), pr.project_url());
        let args: Vec<&str> = match pr.forge() {
            Forge::GitHub => vec!["pr", "view", &url, "--json", "state"],
            Forge::GitLab => vec!["mr", "view", &number, "--repo", &project, "--output", "json"],
        };
        let mut cmd = sync_command(cli);
        cmd.args(&args).env("PATH", login_path()).env("GH_PROMPT_DISABLED", "1").env("NO_COLOR", "1").stdin(Stdio::null());
        let out = activity::output_sync(ActivityKind::Forge, &mut cmd).ok()?;
        out.status.success().then(|| Self::parse(&out.stdout)).flatten()
    }

    /// `gh` says `OPEN`, `MERGED` or `CLOSED`; `glab` says `opened`, `merged`, `closed` or `locked`.
    fn parse(json: &[u8]) -> Option<Self> {
        #[derive(Deserialize)]
        struct View {
            state: String,
        }
        let view: View = serde_json::from_slice(json).ok()?;
        match view.state.to_ascii_lowercase().as_str() {
            "open" | "opened" => Some(Self::Open),
            "merged" => Some(Self::Merged),
            "closed" | "locked" => Some(Self::Closed),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_clis() {
        assert_eq!(RequestState::parse(br#"{"state":"MERGED"}"#), Some(RequestState::Merged));
        assert_eq!(RequestState::parse(br#"{"iid":3,"state":"opened","title":"x"}"#), Some(RequestState::Open));
        assert_eq!(RequestState::parse(br#"{"state":"locked"}"#), Some(RequestState::Closed));
        assert_eq!(RequestState::parse(br#"{"state":"draft?"}"#), None);
        assert_eq!(RequestState::parse(b"oops"), None);
    }
}
