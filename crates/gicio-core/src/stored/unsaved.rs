//! Work that would be lost with a review copy or a clone: changes not committed, and commits that
//! no remote has.

use crate::git;
use crate::pull_request::worktree;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unsaved {
    /// Files changed or added and not committed.
    pub uncommitted: usize,
    /// Commits made in the copy (or on the clone's branches) that no remote has, as far as the
    /// clone knows (a push to a fork is not seen).
    pub unpushed: usize,
    /// git could not tell (e.g. the clone the copy belonged to is gone).
    pub unknown: bool,
}

impl Unsaved {
    pub fn any(&self) -> bool {
        self.uncommitted > 0 || self.unpushed > 0 || self.unknown
    }

    const UNKNOWN: Self = Self { uncommitted: 0, unpushed: 0, unknown: true };

    pub fn of_review_copy(dir: &Path) -> Self {
        if worktree::existing(dir).is_none() {
            return Self::UNKNOWN;
        }
        let status = git::git_str(dir, &["status", "--porcelain"]);
        let unpushed = local_commits(dir);
        match (status, unpushed) {
            (Ok(status), Some(unpushed)) => Self { uncommitted: status.lines().count(), unpushed, unknown: false },
            _ => Self::UNKNOWN,
        }
    }

    /// gicio's clones have nothing checked out, so only their branches can hold anything.
    pub fn of_clone(dir: &Path) -> Self {
        match count(dir, &["rev-list", "--count", "--branches", "--not", "--remotes"]) {
            Some(unpushed) => Self { uncommitted: 0, unpushed, unknown: false },
            None => Self::UNKNOWN,
        }
    }
}

/// Commits on top of what was last checked out in the copy (the request's latest commit) that no
/// remote has. Without that point in the reflog, every commit no remote has counts.
fn local_commits(dir: &Path) -> Option<usize> {
    let mut args = vec!["rev-list", "--count", "HEAD", "--not", "--remotes"];
    let checked_out = last_checkout(dir);
    args.extend(checked_out.as_deref());
    count(dir, &args)
}

/// The newest reflog entry of HEAD that was not a commit: creating the copy, checking out a newer
/// version of the request, or taking a commit back.
fn last_checkout(dir: &Path) -> Option<String> {
    let log = git::git_str(dir, &["reflog", "--format=%H%x09%gs", "HEAD"]).ok()?;
    // Trimmed output may lose the tab of an entry without a subject (creating the copy).
    log.lines().map(|l| l.split_once('\t').unwrap_or((l, ""))).find(|(_, subject)| !subject.starts_with("commit")).map(|(hash, _)| hash.to_string())
}

fn count(dir: &Path, args: &[&str]) -> Option<usize> {
    git::git_str(dir, args).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let ok = Command::new("git").current_dir(dir).args(["-c", "user.email=t@t", "-c", "user.name=t"]).args(args).status().unwrap().success();
        assert!(ok, "git {args:?}");
    }

    /// A server, a clone of it with one pushed commit, and a review copy (worktree) of the clone.
    fn setup(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base = std::env::temp_dir().join(format!("gicio-test-unsaved-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        git(&base, &["init", "-q", "--bare", "server.git"]);
        git(&base, &["clone", "-q", "server.git", "clone"]);
        let clone = base.join("clone");
        git(&clone, &["commit", "-q", "--allow-empty", "-m", "first"]);
        git(&clone, &["push", "-q", "origin", "HEAD"]);
        // Like a request's commit: fetched, but no remote-tracking branch has it.
        git(&clone, &["commit", "-q", "--allow-empty", "-m", "request"]);
        git(&clone, &["worktree", "add", "-q", "--detach", "../copy", "HEAD"]);
        git(&clone, &["reset", "-q", "--hard", "HEAD~1"]);
        (base.clone(), clone, base.join("copy"))
    }

    #[test]
    fn the_request_itself_is_not_unsaved_work() {
        let (base, clone, copy) = setup("clean");
        assert_eq!(Unsaved::of_review_copy(&copy), Unsaved::default());
        assert!(!Unsaved::of_clone(&clone).any());
        std::fs::write(copy.join("fix.rs"), "x").unwrap();
        git(&copy, &["add", "."]);
        git(&copy, &["commit", "-q", "-m", "fix"]);
        std::fs::write(copy.join("more.rs"), "y").unwrap();
        let u = Unsaved::of_review_copy(&copy);
        assert_eq!((u.uncommitted, u.unpushed, u.unknown), (1, 1, false));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn a_copy_without_its_clone_cannot_be_checked() {
        let (base, clone, copy) = setup("orphan");
        std::fs::remove_dir_all(&clone).unwrap();
        assert!(Unsaved::of_review_copy(&copy).unknown);
        assert!(Unsaved::of_review_copy(&base.join("missing")).unknown);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn branches_of_a_clone_that_no_remote_has() {
        let (base, clone, _) = setup("branch");
        git(&clone, &["commit", "-q", "--allow-empty", "-m", "local"]);
        assert_eq!(Unsaved::of_clone(&clone).unpushed, 1);
        std::fs::remove_dir_all(&base).unwrap();
    }
}
