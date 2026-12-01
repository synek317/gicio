//! Telling which git remote of a local clone points at the project of a request.

use super::{ForgeHost, ProjectPath, PullRequestUrl};
use crate::domain::RepoRoot;
use crate::git;
use anyhow::{bail, Result};
use std::fmt;

/// The name of a git remote (`origin`, `upstream`), safe to pass to git as an argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteName(String);

impl RemoteName {
    pub fn new(raw: &str) -> Result<Self> {
        if raw.is_empty() || raw.starts_with('-') || raw.chars().any(|c| c.is_whitespace() || c.is_control()) {
            bail!("invalid remote name: {raw:?}");
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RemoteName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Host and project a remote URL points at, in any form git accepts for a server:
/// `https://host/a/b.git`, `ssh://git@host:22/a/b`, `git@host:a/b.git`. `None` for local paths.
pub(super) fn location(url: &str) -> Option<(ForgeHost, ProjectPath)> {
    let (authority, path) = match url.split_once("://") {
        Some((_, rest)) => rest.split_once('/')?,
        // scp-like `[user@]host:path`, as long as no `/` comes before the `:`.
        None => {
            let (host, path) = url.split_once(':')?;
            if host.contains('/') {
                return None;
            }
            (host, path)
        }
    };
    let host = authority.rsplit('@').next()?;
    let host = ForgeHost::new(host.split(':').next()?).ok()?;
    Some((host, ProjectPath::new(path).ok()?))
}

/// Whether a remote URL points at the project of `pr`.
fn points_at(remote_url: &str, pr: &PullRequestUrl) -> bool {
    location(remote_url).is_some_and(|(host, project)| host.name() == pr.host().name() && project.same_as(pr.project()))
}

/// The remote of `root` that points at the project of `pr`, preferring `origin`.
pub fn find(root: &RepoRoot, pr: &PullRequestUrl) -> Option<RemoteName> {
    // Exits with an error when there are no remotes at all.
    let config = git::git_str(root.path(), &["config", "--get-regexp", r"^remote\..*\.url$"]).ok()?;
    let mut found: Vec<RemoteName> = config
        .lines()
        .filter_map(|line| line.split_once(' '))
        .filter(|(_, url)| points_at(url.trim(), pr))
        .filter_map(|(key, _)| RemoteName::new(key.strip_prefix("remote.")?.strip_suffix(".url")?).ok())
        .collect();
    found.sort_by_key(|r| r.as_str() != "origin");
    found.into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(url: &str) -> PullRequestUrl {
        PullRequestUrl::parse(url).unwrap()
    }

    #[test]
    fn recognises_every_remote_url_form() {
        let p = pr("https://github.com/Owner/Repo/pull/1");
        for url in ["https://github.com/owner/repo.git", "https://user@github.com/Owner/Repo", "git@github.com:Owner/Repo.git", "ssh://git@github.com:22/owner/repo.git", "git://github.com/owner/repo"] {
            assert!(points_at(url, &p), "{url}");
        }
    }

    #[test]
    fn other_projects_hosts_and_local_paths_do_not_match() {
        let p = pr("https://gitlab.com/group/sub/project/-/merge_requests/1");
        assert!(points_at("git@gitlab.com:group/sub/project.git", &p));
        for url in ["git@gitlab.com:group/project.git", "git@github.com:group/sub/project.git", "/srv/git/group/sub/project", "../project"] {
            assert!(!points_at(url, &p), "{url}");
        }
    }

    #[test]
    fn remote_names_cannot_pass_for_options() {
        assert!(RemoteName::new("origin").is_ok());
        assert!(RemoteName::new("-c").is_err());
        assert!(RemoteName::new("").is_err());
    }
}
