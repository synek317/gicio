//! Which request a review copy or a progress file in gicio's directories belongs to, read from its
//! path alone (see `GicioHome` and `LegacyDirs` for the layouts), so that everything kept for one
//! request is shown and cleaned up together.

use crate::pull_request::{Forge, PullNumber, PullRequestUrl};
use std::path::{Component, Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestKey {
    /// `host/group/project`, lower case: forges ignore case, and the old layout kept it.
    project: String,
    forge: Forge,
    number: PullNumber,
}

/// What an entry of `~/.gicio` named after a request is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeEntry {
    ReviewCopy,
    Progress,
    /// A review moved aside when one was started fresh (`project@mr-12.1700000000.json`).
    SetAside,
}

impl RequestKey {
    /// `host/…/project@mr-12` (a directory), `…@mr-12.json` or `…@mr-12.<stamp>.json`, relative to
    /// `~/.gicio`.
    pub fn from_home(rel: &Path, is_dir: bool) -> Option<(Self, HomeEntry)> {
        let segments = segments(rel)?;
        let (name, parents) = segments.split_last()?;
        let (project, request) = name.split_once('@')?;
        let (request, entry) = match (is_dir, request.strip_suffix(".json")) {
            (true, None) => (request, HomeEntry::ReviewCopy),
            (false, Some(r)) => match r.split_once('.') {
                None => (r, HomeEntry::Progress),
                Some((r, stamp)) if !stamp.is_empty() && stamp.bytes().all(|b| b.is_ascii_digit()) => (r, HomeEntry::SetAside),
                Some(_) => return None,
            },
            _ => return None,
        };
        let (forge, number) = parse_request(request)?;
        Some((Self::new(parents, project, forge, number)?, entry))
    }

    /// `host/…/Project/Project-mr-7`, relative to the old `pull-requests` directory.
    pub fn from_legacy(rel: &Path) -> Option<Self> {
        let segments = segments(rel)?;
        let (name, parents) = segments.split_last()?;
        let (project, parents) = parents.split_last()?;
        let request = name.strip_prefix(project.as_str())?.strip_prefix('-')?;
        let (forge, number) = parse_request(request)?;
        Self::new(parents, project, forge, number)
    }

    fn new(parents: &[String], project: &str, forge: Forge, number: PullNumber) -> Option<Self> {
        // A host and at least an owner above the project.
        if parents.len() < 2 || project.is_empty() {
            return None;
        }
        let path = parents.iter().map(String::as_str).chain([project]).collect::<Vec<_>>().join("/");
        Some(Self { project: path.to_ascii_lowercase(), forge, number })
    }

    /// The request's address as well as it can be told from the path (https is assumed).
    pub fn url(&self) -> Option<PullRequestUrl> {
        let (host_dir, project) = self.project.split_once('/')?;
        let host = match host_dir.rsplit_once('_') {
            Some((name, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => format!("{name}:{port}"),
            _ => host_dir.to_string(),
        };
        let url = match self.forge {
            Forge::GitHub => format!("https://{host}/{project}/pull/{}", self.number),
            Forge::GitLab => format!("https://{host}/{project}/-/merge_requests/{}", self.number),
        };
        PullRequestUrl::parse(&url).ok()
    }

    /// `group/project MR !12`.
    pub fn label(&self) -> String {
        let project = self.project.split_once('/').map(|(_, p)| p).unwrap_or(&self.project);
        format!("{project} {}", self.forge.label(self.number))
    }

    /// Stable and unique: identifies the request among everything listed.
    pub fn id(&self) -> String {
        format!("{}@{}-{}", self.project, self.forge.tag(), self.number)
    }
}

fn segments(rel: &Path) -> Option<Vec<String>> {
    rel.components()
        .map(|c| match c {
            Component::Normal(s) => s.to_str().map(str::to_string),
            _ => None,
        })
        .collect()
}

/// `mr-12` or `pr-3`.
fn parse_request(raw: &str) -> Option<(Forge, PullNumber)> {
    let (tag, number) = raw.split_once('-')?;
    let forge = [Forge::GitHub, Forge::GitLab].into_iter().find(|f| f.tag() == tag)?;
    Some((forge, PullNumber::parse(number).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_layout_of_gicio_home() {
        let (key, entry) = RequestKey::from_home(Path::new("gitlab.com/group/sub/my.project@mr-12"), true).unwrap();
        assert_eq!(entry, HomeEntry::ReviewCopy);
        assert_eq!(key.label(), "group/sub/my.project MR !12");
        assert_eq!(key.url().unwrap().to_string(), "https://gitlab.com/group/sub/my.project/-/merge_requests/12");
        let (same, entry) = RequestKey::from_home(Path::new("gitlab.com/group/sub/my.project@mr-12.json"), false).unwrap();
        assert_eq!((same, entry), (key.clone(), HomeEntry::Progress));
        let (same, entry) = RequestKey::from_home(Path::new("gitlab.com/group/sub/my.project@mr-12.1700000000.json"), false).unwrap();
        assert_eq!((same, entry), (key, HomeEntry::SetAside));
    }

    #[test]
    fn ignores_what_gicio_does_not_name_so() {
        for (rel, dir) in [("github.com/o/r", true), ("github.com/o/r@pr-1", false), ("github.com/o/r@pr-1.json", true), ("github.com/o/r@pr-0", true), ("github.com/o/r@xr-1", true), ("github.com/r@pr-1", true), ("github.com/o/r@pr-1.json.tmp", false), ("github.com/o/r@pr-1.x.json", false)] {
            assert!(RequestKey::from_home(Path::new(rel), dir).is_none(), "{rel}");
        }
    }

    #[test]
    fn reads_the_old_layout_and_matches_the_new_one() {
        let old = RequestKey::from_legacy(Path::new("git.example.com_8080/G/Proj/Proj-pr-7")).unwrap();
        let (new, _) = RequestKey::from_home(Path::new("git.example.com_8080/g/proj@pr-7"), true).unwrap();
        assert_eq!(old, new);
        assert_eq!(old.url().unwrap().to_string(), "https://git.example.com:8080/g/proj/pull/7");
        assert!(RequestKey::from_legacy(Path::new("github.com/o/Proj/Other-pr-7")).is_none());
        assert!(RequestKey::from_legacy(Path::new("github.com/o/Proj/Proj-pr-x")).is_none());
    }
}
