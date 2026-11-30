//! The directories that belong to gicio: everything in them was made by gicio, so cleaning up may
//! delete it. Nothing outside them is ever deleted, except review files in a repository's git
//! directory (see `Removal`).

use crate::pull_request::{GicioHome, LegacyDirs};
use std::path::{Path, PathBuf};

pub struct StorageRoots {
    pub home: GicioHome,
    /// Where versions before `~/.gicio` kept requests (the app's data directory).
    pub legacy: Option<LegacyDirs>,
}

impl StorageRoots {
    pub fn new(home: GicioHome, legacy: Option<LegacyDirs>) -> Self {
        Self { home, legacy }
    }

    fn dirs(&self) -> Vec<PathBuf> {
        let mut dirs = vec![self.home.path().to_path_buf()];
        if let Some(l) = &self.legacy {
            dirs.extend([l.review_copies(), l.clones()]);
        }
        dirs
    }

    /// Whether `path` lies strictly inside one of gicio's directories (symbolic links resolved, so
    /// a link cannot lead out of them).
    pub fn owns(&self, path: &Path) -> bool {
        let Some(path) = resolved(path) else { return false };
        self.dirs().iter().filter_map(|d| std::fs::canonicalize(d).ok()).any(|root| path != root && path.starts_with(&root))
    }
}

/// `path` with its directory resolved; the last part stays as it is (it may be a link itself).
fn resolved(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?;
    if name == ".." || name == "." {
        return None;
    }
    Some(std::fs::canonicalize(path.parent()?).ok()?.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owns_only_what_is_inside_its_directories() {
        let base = std::env::temp_dir().join(format!("gicio-test-roots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let home = base.join("home");
        std::fs::create_dir_all(home.join(".gicio/github.com/a")).unwrap();
        std::fs::create_dir_all(base.join("data/pull-requests")).unwrap();
        std::fs::create_dir_all(base.join("mine")).unwrap();
        let roots = StorageRoots::new(GicioHome::in_home(&home).unwrap(), Some(LegacyDirs::new(base.join("data"))));
        assert!(roots.owns(&home.join(".gicio/github.com/a/b@pr-1")));
        assert!(roots.owns(&base.join("data/pull-requests/x")));
        assert!(!roots.owns(&home.join(".gicio")), "never the directory itself");
        assert!(!roots.owns(&base.join("mine/repo")));
        assert!(!roots.owns(&home.join(".gicio/github.com/a/../../../../mine/repo")));
        assert!(!roots.owns(&home.join(".gicio/github.com/..")));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(base.join("mine"), home.join(".gicio/github.com/link")).unwrap();
            assert!(!roots.owns(&home.join(".gicio/github.com/link/repo")), "a link does not lead out");
            assert!(roots.owns(&home.join(".gicio/github.com/link")), "the link itself is gicio's");
        }
        std::fs::remove_dir_all(&base).unwrap();
    }
}
