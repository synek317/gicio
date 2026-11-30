//! Title, description and target branch of a request, from the forge's own CLI (`gh`, `glab`) when
//! it is installed and signed in. Without it the review goes by the commit messages, and the
//! target branch is taken from git alone.

use super::{Forge, PullRequestUrl};
use crate::activity::{self, ActivityKind};
use crate::ai::{login_path, resolve_program};
use crate::domain::GitRef;
use crate::process::sync_command;
use serde::Deserialize;
use std::process::Stdio;

pub struct Metadata {
    pub title: String,
    pub description: String,
    pub target_branch: GitRef,
}

impl Metadata {
    /// What the request says it does, as the review's description.
    pub fn intent(&self) -> String {
        format!("{}\n\n{}", self.title.trim(), self.description.trim()).trim().to_string()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GhView {
    title: String,
    #[serde(default)]
    body: String,
    base_ref_name: String,
}

#[derive(Deserialize)]
struct GlabView {
    title: String,
    #[serde(default)]
    description: Option<String>,
    target_branch: String,
}

pub fn fetch(pr: &PullRequestUrl) -> Option<Metadata> {
    let cli = resolve_program(pr.forge().cli())?;
    let (url, number, project) = (pr.to_string(), pr.number().to_string(), pr.project_url());
    let args: Vec<&str> = match pr.forge() {
        Forge::GitHub => vec!["pr", "view", &url, "--json", "title,body,baseRefName"],
        Forge::GitLab => vec!["mr", "view", &number, "--repo", &project, "--output", "json"],
    };
    let mut cmd = sync_command(cli);
    cmd.args(&args).env("PATH", login_path()).env("GH_PROMPT_DISABLED", "1").env("NO_COLOR", "1").stdin(Stdio::null());
    let out = activity::output_sync(ActivityKind::Forge, &mut cmd).ok()?;
    out.status.success().then(|| parse(pr.forge(), &out.stdout)).flatten()
}

fn parse(forge: Forge, json: &[u8]) -> Option<Metadata> {
    let (title, description, branch) = match forge {
        Forge::GitHub => serde_json::from_slice::<GhView>(json).ok().map(|v| (v.title, v.body, v.base_ref_name))?,
        Forge::GitLab => serde_json::from_slice::<GlabView>(json).ok().map(|v| (v.title, v.description.unwrap_or_default(), v.target_branch))?,
    };
    Some(Metadata { title, description, target_branch: GitRef::new(&branch).ok()? })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gh_output() {
        let m = parse(Forge::GitHub, br#"{"title":"Add login","body":"Closes #3\n","baseRefName":"develop"}"#).unwrap();
        assert_eq!(m.target_branch.as_str(), "develop");
        assert_eq!(m.intent(), "Add login\n\nCloses #3");
    }

    #[test]
    fn reads_glab_output_without_a_description() {
        let m = parse(Forge::GitLab, br#"{"iid":4,"title":"Fix it","description":null,"target_branch":"main","state":"opened"}"#).unwrap();
        assert_eq!(m.target_branch.as_str(), "main");
        assert_eq!(m.intent(), "Fix it");
    }

    #[test]
    fn ignores_unexpected_output() {
        assert!(parse(Forge::GitHub, b"not json").is_none());
        assert!(parse(Forge::GitHub, br#"{"title":"x","baseRefName":"-bad"}"#).is_none());
    }
}
