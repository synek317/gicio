//! A path that may be deleted: inside gicio's own directories, or a review file in a git
//! directory. Nothing else can be made into one, so cleaning up cannot reach the reviewer's own
//! files and checkouts.

use super::roots::StorageRoots;
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Removal(PathBuf);

impl Removal {
    /// Anything inside `~/.gicio` or the old directories of the app.
    pub fn owned(roots: &StorageRoots, path: &Path) -> Result<Self> {
        if !roots.owns(path) {
            bail!("{} is not in gicio's own directories", path.display());
        }
        Ok(Self(path.to_path_buf()))
    }

    /// `<git dir>/gicio/review-*.json`, the review of a repository's own changes.
    pub fn review_file(path: &Path) -> Result<Self> {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let dir = path.parent().filter(|d| d.file_name().is_some_and(|n| n == "gicio"));
        let in_git_dir = dir.and_then(Path::parent).is_some_and(|g| g.join("HEAD").is_file());
        let is_file = std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file());
        if !(name.starts_with("review-") && name.ends_with(".json") && in_git_dir && is_file) {
            bail!("{} is not a review kept by gicio", path.display());
        }
        Ok(Self(path.to_path_buf()))
    }

    /// Deletes it (a link, not what it points to). Already gone is fine.
    pub fn remove(self) -> Result<()> {
        let Ok(meta) = std::fs::symlink_metadata(&self.0) else { return Ok(()) };
        let done = if meta.is_dir() { std::fs::remove_dir_all(&self.0) } else { std::fs::remove_file(&self.0) };
        done.with_context(|| format!("cannot delete {}", self.0.display()))
    }
}

/// Removes the directories left empty above `path`, as long as they are gicio's.
pub fn remove_empty_parents(roots: &StorageRoots, path: &Path) {
    let mut dir = path.parent();
    while let Some(d) = dir {
        if !roots.owns(d) || std::fs::remove_dir(d).is_err() {
            return;
        }
        dir = d.parent();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull_request::GicioHome;

    #[test]
    fn only_gicio_paths_can_be_removed() {
        let base = std::env::temp_dir().join(format!("gicio-test-removal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let copy = base.join(".gicio/github.com/o/r@pr-1");
        std::fs::create_dir_all(copy.join("src")).unwrap();
        std::fs::write(copy.join("src/a.rs"), "a").unwrap();
        let repo = base.join("repo");
        std::fs::create_dir_all(repo.join(".git/gicio")).unwrap();
        std::fs::write(repo.join(".git/HEAD"), "ref: refs/heads/main").unwrap();
        std::fs::write(repo.join(".git/gicio/review-uncommitted.json"), "{}").unwrap();
        std::fs::write(repo.join(".git/config"), "").unwrap();
        let roots = StorageRoots::new(GicioHome::in_home(&base).unwrap(), None);

        assert!(Removal::owned(&roots, &repo).is_err());
        assert!(Removal::review_file(&repo.join(".git/config")).is_err());
        assert!(Removal::review_file(&repo.join("src/review-x.json")).is_err());
        Removal::review_file(&repo.join(".git/gicio/review-uncommitted.json")).unwrap().remove().unwrap();
        assert!(repo.join(".git/HEAD").exists());

        Removal::owned(&roots, &copy).unwrap().remove().unwrap();
        assert!(!copy.exists());
        remove_empty_parents(&roots, &copy);
        assert!(!base.join(".gicio/github.com").exists());
        assert!(base.join(".gicio").exists(), "gicio's directory itself stays");
        std::fs::remove_dir_all(&base).unwrap();
    }
}
