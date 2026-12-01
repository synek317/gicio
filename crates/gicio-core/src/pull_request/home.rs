//! Where gicio keeps what it needs for requests: a directory of its own (`~/.gicio`), laid out by
//! host and project path, so the same request always lands in the same place whichever directory
//! gicio is started from.

use super::PullRequestUrl;
use crate::store::ReviewFile;
use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

/// gicio's own directory, e.g. `~/.gicio`. For request `!12` of `gitlab.com/group/project` it holds:
/// - `gitlab.com/group/project`: gicio's clone of the project, when the reviewer has none;
/// - `gitlab.com/group/project@mr-12`: the review copy of the request;
/// - `gitlab.com/group/project@mr-12.json`: the progress of its review.
///
/// `@` is never part of a project name, so these cannot clash with another project's clone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GicioHome(PathBuf);

impl GicioHome {
    pub fn new(path: PathBuf) -> Result<Self> {
        if !path.is_absolute() {
            bail!("gicio's directory must be an absolute path: {}", path.display());
        }
        Ok(Self(path))
    }

    /// `~/.gicio` of the given home directory.
    pub fn in_home(home: &Path) -> Result<Self> {
        Self::new(home.join(".gicio"))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// gicio's own clone of the request's project.
    pub fn clone_dir(&self, pr: &PullRequestUrl) -> PathBuf {
        self.0.join(pr.host().dir()).join(pr.project().key_dir())
    }

    /// The review copy of the request.
    pub fn review_copy(&self, pr: &PullRequestUrl) -> PathBuf {
        self.with_suffix(pr, "")
    }

    /// The progress of the request's review: it belongs to the request, not to the directory or
    /// clone it was reviewed in.
    pub fn progress(&self, pr: &PullRequestUrl) -> Result<ReviewFile> {
        ReviewFile::new(self.with_suffix(pr, ".json"))
    }

    fn with_suffix(&self, pr: &PullRequestUrl, suffix: &str) -> PathBuf {
        let clone = self.clone_dir(pr);
        let name = clone.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        clone.with_file_name(format!("{name}@{}-{}{suffix}", pr.forge().tag(), pr.number()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A home directory that is absolute on every platform (`/Users/me` is not on Windows).
    fn me() -> PathBuf {
        std::env::temp_dir().join("me")
    }

    fn home() -> GicioHome {
        GicioHome::in_home(&me()).unwrap()
    }

    #[test]
    fn lays_out_requests_by_host_and_project() {
        let pr = PullRequestUrl::parse("https://GitLab.com/Group/Sub/My.Project/-/merge_requests/12").unwrap();
        let base = me().join(".gicio/gitlab.com/group/sub");
        assert_eq!(home().clone_dir(&pr), base.join("my.project"));
        assert_eq!(home().review_copy(&pr), base.join("my.project@mr-12"));
        assert_eq!(home().progress(&pr).unwrap().path(), base.join("my.project@mr-12.json"));
    }

    #[test]
    fn the_same_request_written_differently_is_kept_in_one_place() {
        let a = PullRequestUrl::parse("https://github.com/Owner/Repo/pull/3/files").unwrap();
        let b = PullRequestUrl::parse("github.com/owner/repo/pull/3").unwrap();
        assert_eq!(home().progress(&a).unwrap(), home().progress(&b).unwrap());
        assert_eq!(home().review_copy(&a), me().join(".gicio/github.com/owner/repo@pr-3"));
    }

    #[test]
    fn ports_stay_apart_and_paths_must_be_absolute() {
        let pr = PullRequestUrl::parse("http://git.example.com:8080/g/p/-/merge_requests/1").unwrap();
        assert_eq!(home().clone_dir(&pr), me().join(".gicio/git.example.com_8080/g/p"));
        assert!(GicioHome::new(PathBuf::from(".gicio")).is_err());
    }
}
