//! The progress of a request's review is kept per request (see `GicioHome::progress`). Versions
//! before kept it in the git directory of the review copy, which is lost whenever the copy is made
//! again (from another clone, or after it was deleted); such a review is taken over once.

use super::worktree::BASE_REF;
use crate::domain::{GitRef, RepoRoot};
use crate::store::{ReviewFile, StoreKey};
use anyhow::{Context, Result};

/// Moves the review kept the old way in `review_copy` to `file`, unless `file` already holds one.
/// Moved, not copied: a review started fresh later must not bring the old one back.
pub fn adopt(review_copy: &RepoRoot, file: &ReviewFile) -> Result<()> {
    let old = ReviewFile::in_repo(review_copy, &StoreKey::for_base(&GitRef::new(BASE_REF)?))?;
    if file.exists() || !old.exists() {
        return Ok(());
    }
    let dir = file.path().parent().context("no directory for the review")?;
    std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    if std::fs::rename(old.path(), file.path()).is_err() {
        std::fs::copy(old.path(), file.path()).with_context(|| format!("cannot move {} to {}", old.path().display(), file.path().display()))?;
        std::fs::remove_file(old.path()).with_context(|| format!("cannot remove {}", old.path().display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::process::Command;

    fn repo(name: &str) -> RepoRoot {
        let dir = std::env::temp_dir().join(format!("gicio-test-adopt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(Command::new("git").current_dir(&dir).args(["init", "-q"]).status().unwrap().success());
        RepoRoot::new(dir).unwrap()
    }

    fn old_store(root: &RepoRoot) -> ReviewFile {
        ReviewFile::in_repo(root, &StoreKey::for_base(&GitRef::new(BASE_REF).unwrap())).unwrap()
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn takes_over_a_review_kept_in_the_review_copy_once() {
        let root = repo("move");
        let file = ReviewFile::new(root.path().join("kept").join("p@mr-1.json")).unwrap();
        write(old_store(&root).path(), "old");
        adopt(&root, &file).unwrap();
        assert_eq!(std::fs::read_to_string(file.path()).unwrap(), "old");
        assert!(!old_store(&root).exists(), "moved, so starting fresh cannot bring it back");
        std::fs::remove_dir_all(root.path()).unwrap();
    }

    #[test]
    fn a_review_kept_per_request_wins() {
        let root = repo("keep");
        let file = ReviewFile::new(root.path().join("p@mr-1.json")).unwrap();
        write(file.path(), "new");
        write(old_store(&root).path(), "old");
        adopt(&root, &file).unwrap();
        assert_eq!(std::fs::read_to_string(file.path()).unwrap(), "new");
        let nothing_kept = repo("none");
        adopt(&nothing_kept, &ReviewFile::new(root.path().join("other.json")).unwrap()).unwrap();
        assert!(!root.path().join("other.json").exists());
        std::fs::remove_dir_all(root.path()).unwrap();
        std::fs::remove_dir_all(nothing_kept.path()).unwrap();
    }
}
