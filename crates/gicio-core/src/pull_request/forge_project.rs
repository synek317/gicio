//! A project on a forge, however it is named: in a request's URL or in a git remote.

use super::remote;
use super::{ForgeHost, ProjectPath, PullRequestUrl};
use crate::git;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ForgeProject {
    host: ForgeHost,
    project: ProjectPath,
}

impl ForgeProject {
    pub fn new(host: ForgeHost, project: ProjectPath) -> Self {
        Self { host, project }
    }

    pub fn of_request(url: &PullRequestUrl) -> Self {
        Self::new(url.host().clone(), url.project().clone())
    }

    /// The projects the remotes of the repository at `dir` point at; none for local remotes or
    /// where git cannot tell.
    pub fn of_remotes(dir: &Path) -> Vec<Self> {
        // Exits with an error when there are no remotes at all.
        let Ok(config) = git::git_str(dir, &["config", "--get-regexp", r"^remote\..*\.url$"]) else { return Vec::new() };
        config.lines().filter_map(|line| line.split_once(' ')).filter_map(|(_, url)| remote::location(url.trim())).map(|(host, project)| Self::new(host, project)).collect()
    }

    /// The same host (over any port) and project (in any case).
    pub fn same_as(&self, other: &ForgeProject) -> bool {
        self.host.name() == other.host.name() && self.project.same_as(&other.project)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(host: &str, path: &str) -> ForgeProject {
        ForgeProject::new(ForgeHost::new(host).unwrap(), ProjectPath::new(path).unwrap())
    }

    #[test]
    fn same_project_whatever_the_port_and_case() {
        let pr = ForgeProject::of_request(&PullRequestUrl::parse("https://gitlab.com/Group/App/-/merge_requests/3").unwrap());
        assert!(pr.same_as(&project("gitlab.com:22", "group/app")));
        assert!(!pr.same_as(&project("gitlab.com", "group/other")));
        assert!(!pr.same_as(&project("github.com", "group/app")));
    }
}
