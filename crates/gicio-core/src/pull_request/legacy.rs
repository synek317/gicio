//! Where versions before `~/.gicio` kept requests: in the app's data directory, the clone under
//! `clones/` and the review copy under `pull-requests/`. Review copies found there are still used,
//! so reviews started before keep their copy (with any uncommitted changes in it).

use super::PullRequestUrl;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyDirs(PathBuf);

impl LegacyDirs {
    /// The app's data directory.
    pub fn new(app_data: PathBuf) -> Self {
        Self(app_data)
    }

    /// Where its clones of projects are.
    pub fn clones(&self) -> PathBuf {
        self.0.join("clones")
    }

    /// Where its review copies are.
    pub fn review_copies(&self) -> PathBuf {
        self.0.join("pull-requests")
    }

    pub fn clone_dir(&self, pr: &PullRequestUrl) -> PathBuf {
        self.clones().join(pr.host().dir()).join(pr.project().dir())
    }

    pub fn review_copy(&self, pr: &PullRequestUrl) -> PathBuf {
        let name = format!("{}-{}-{}", pr.project().name(), pr.forge().tag(), pr.number());
        self.review_copies().join(pr.host().dir()).join(pr.project().dir()).join(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_layout() {
        let pr = PullRequestUrl::parse("https://gitlab.com/g/Proj/-/merge_requests/7").unwrap();
        let dirs = LegacyDirs::new(PathBuf::from("/data"));
        assert_eq!(dirs.clone_dir(&pr), PathBuf::from("/data/clones/gitlab.com/g/Proj"));
        assert_eq!(dirs.review_copy(&pr), PathBuf::from("/data/pull-requests/gitlab.com/g/Proj/Proj-mr-7"));
    }
}
