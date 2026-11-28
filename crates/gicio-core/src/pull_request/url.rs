use super::{Forge, ForgeHost, ProjectPath, PullNumber};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

const EXPECTED: &str = "expected a pull request (https://github.com/OWNER/REPO/pull/NUMBER) or a merge request (https://gitlab.com/GROUP/PROJECT/-/merge_requests/NUMBER)";

/// The web address of a GitHub pull request or a GitLab merge request, on any host (also
/// GitHub Enterprise and self-hosted GitLab). Kept in its canonical form: no tab (`/files`,
/// `/diffs`), query or fragment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct PullRequestUrl {
    forge: Forge,
    https: bool,
    host: ForgeHost,
    project: ProjectPath,
    number: PullNumber,
}

impl PullRequestUrl {
    pub fn parse(raw: &str) -> Result<Self> {
        let raw = raw.trim();
        let (https, rest) = match (raw.strip_prefix("https://"), raw.strip_prefix("http://")) {
            (Some(r), _) => (true, r),
            (_, Some(r)) => (false, r),
            _ if raw.contains("://") => bail!("{EXPECTED}"),
            _ => (true, raw),
        };
        let rest = rest.split(['?', '#']).next().unwrap_or_default();
        let (host, path) = rest.split_once('/').context(EXPECTED)?;
        let host = ForgeHost::new(host).context(EXPECTED)?;
        let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        let (forge, project_len, number_at) = if let Some(i) = segments.windows(2).position(|w| w == ["-", "merge_requests"]) {
            (Forge::GitLab, i, i + 2)
        } else if segments.get(2) == Some(&"pull") {
            (Forge::GitHub, 2, 3)
        } else {
            bail!("{EXPECTED}");
        };
        let project = ProjectPath::new(&segments[..project_len].join("/")).context(EXPECTED)?;
        let number = PullNumber::parse(segments.get(number_at).context(EXPECTED)?)?;
        Ok(Self { forge, https, host, project, number })
    }

    pub fn forge(&self) -> Forge {
        self.forge
    }

    pub fn host(&self) -> &ForgeHost {
        &self.host
    }

    pub fn project(&self) -> &ProjectPath {
        &self.project
    }

    pub fn number(&self) -> PullNumber {
        self.number
    }

    /// `PR #12` or `MR !12`.
    pub fn label(&self) -> String {
        self.forge.label(self.number)
    }

    fn scheme(&self) -> &'static str {
        if self.https { "https" } else { "http" }
    }

    /// The project's web page, which is also how the forges' CLIs name a repository.
    pub fn project_url(&self) -> String {
        format!("{}://{}/{}", self.scheme(), self.host, self.project)
    }

    /// Where `git clone` gets the project when there is no local clone of it.
    pub fn clone_url(&self) -> String {
        format!("{}.git", self.project_url())
    }
}

impl fmt::Display for PullRequestUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.forge {
            Forge::GitHub => write!(f, "{}/pull/{}", self.project_url(), self.number),
            Forge::GitLab => write!(f, "{}/-/merge_requests/{}", self.project_url(), self.number),
        }
    }
}

impl TryFrom<String> for PullRequestUrl {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::parse(&s)
    }
}

impl From<PullRequestUrl> for String {
    fn from(u: PullRequestUrl) -> String {
        u.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_pull_requests_with_tabs_and_fragments() {
        let u = PullRequestUrl::parse(" https://github.com/Owner/Repo/pull/12/files?w=1#diff-abc ").unwrap();
        assert_eq!(u.forge(), Forge::GitHub);
        assert_eq!(u.host().as_str(), "github.com");
        assert_eq!(u.project().as_str(), "Owner/Repo");
        assert_eq!(u.number().get(), 12);
        assert_eq!(u.to_string(), "https://github.com/Owner/Repo/pull/12");
        assert_eq!(u.clone_url(), "https://github.com/Owner/Repo.git");
        assert_eq!(u.label(), "PR #12");
    }

    #[test]
    fn gitlab_merge_requests_in_nested_groups_on_any_host() {
        let u = PullRequestUrl::parse("http://git.example.com:8080/group/sub/project/-/merge_requests/345/diffs").unwrap();
        assert_eq!(u.forge(), Forge::GitLab);
        assert_eq!(u.host().as_str(), "git.example.com:8080");
        assert_eq!(u.project().as_str(), "group/sub/project");
        assert_eq!(u.to_string(), "http://git.example.com:8080/group/sub/project/-/merge_requests/345");
        assert_eq!(u.label(), "MR !345");
    }

    #[test]
    fn the_scheme_may_be_left_out() {
        assert_eq!(PullRequestUrl::parse("github.com/a/b/pull/1").unwrap().to_string(), "https://github.com/a/b/pull/1");
    }

    #[test]
    fn rejects_other_pages() {
        for bad in [
            "https://github.com/a/b",
            "https://github.com/a/b/issues/3",
            "https://github.com/a/b/pull/",
            "https://github.com/a/b/pull/x",
            "https://github.com/a/pull/3",
            "https://gitlab.com/g/p/-/issues/3",
            "ssh://github.com/a/b/pull/1",
            "/Users/me/repo",
            "",
        ] {
            assert!(PullRequestUrl::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn round_trips_through_serde() {
        let u = PullRequestUrl::parse("https://gitlab.com/g/p/-/merge_requests/2").unwrap();
        let json = serde_json::to_string(&u).unwrap();
        assert_eq!(json, "\"https://gitlab.com/g/p/-/merge_requests/2\"");
        assert_eq!(serde_json::from_str::<PullRequestUrl>(&json).unwrap(), u);
    }
}
