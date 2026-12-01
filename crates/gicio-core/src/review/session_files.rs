//! File operations the reviewer starts from the file list: rename, duplicate, delete. Like an edit,
//! what they bring into the change is the reviewer's own doing and needs no review.

use super::Session;
use crate::domain::{ChunkId, FilePath};
use super::RefreshReport;
use anyhow::{bail, Context, Result};
use std::path::Path;

fn create_parent(abs: &Path, path: &FilePath) -> Result<()> {
    match abs.parent() {
        Some(dir) => std::fs::create_dir_all(dir).with_context(|| format!("cannot create the folder of {path}")),
        None => Ok(()),
    }
}

impl Session {
    /// The file as it is in the working tree, which must be a regular file.
    fn existing_file(&self, path: &FilePath) -> Result<std::path::PathBuf> {
        let abs = self.state.repo.join(path);
        if !abs.is_file() {
            bail!("{path} is not a file in the working tree");
        }
        Ok(abs)
    }

    /// A path a file can be renamed or copied to: inside the repository and not taken yet.
    fn free_target(&self, path: &FilePath) -> Result<std::path::PathBuf> {
        let abs = self.state.repo.join(path);
        if abs.symlink_metadata().is_ok() {
            bail!("{path} already exists");
        }
        Ok(abs)
    }

    /// Moves `from` to `to`. Lines of the change keep their status; lines the move adds to it
    /// (the whole file shows up as new under its new name) count as accepted.
    pub fn rename_file(&mut self, from: &FilePath, to: &FilePath, after: Option<ChunkId>) -> Result<RefreshReport> {
        if from == to {
            bail!("the new name is the same as the old one");
        }
        let (src, dst) = (self.existing_file(from)?, self.free_target(to)?);
        let moved = [(from.clone(), to.clone())];
        self.record_rename(&[from.clone(), to.clone()], &moved, true, after, || {
            create_parent(&dst, to)?;
            std::fs::rename(&src, &dst).with_context(|| format!("cannot rename {from} to {to}"))
        })
    }

    /// Copies `from` to the new file `to`; the copy counts as accepted.
    pub fn duplicate_file(&mut self, from: &FilePath, to: &FilePath, after: Option<ChunkId>) -> Result<RefreshReport> {
        let (src, dst) = (self.existing_file(from)?, self.free_target(to)?);
        self.record_user_change(std::slice::from_ref(to), after, || {
            create_parent(&dst, to)?;
            std::fs::copy(&src, &dst).map(|_| ()).with_context(|| format!("cannot copy {from} to {to}"))
        })
    }

    /// Deletes `path` from the working tree; the lines that removes count as accepted.
    pub fn delete_file(&mut self, path: &FilePath, after: Option<ChunkId>) -> Result<RefreshReport> {
        let abs = self.existing_file(path)?;
        self.record_user_change(std::slice::from_ref(path), after, || std::fs::remove_file(&abs).with_context(|| format!("cannot delete {path}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::AiBackend;
    use crate::diff::Side;
    use crate::domain::GitRef;
    use crate::review::{LineKey, MarkStatus};
    use crate::stage::StageMode;
    use std::path::PathBuf;
    use std::process::Command;

    /// A repository with `a.rs` committed, one added line in it and the new file `b.rs`.
    fn repo(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gicio-test-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| assert!(Command::new("git").current_dir(&dir).args(args).output().unwrap().status.success());
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@t"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\nfn added() {}\n").unwrap();
        std::fs::write(dir.join("b.rs"), "fn b() {}\n").unwrap();
        dir
    }

    fn open(dir: &Path) -> Session {
        Session::open(dir, GitRef::new("HEAD").unwrap(), AiBackend::default(), StageMode::Memory).unwrap()
    }

    fn path(p: &str) -> FilePath {
        FilePath::new(p).unwrap()
    }

    fn status(s: &Session, p: &str, side: Side, line: u32) -> Option<MarkStatus> {
        s.state.marks.status(&LineKey { path: path(p), side, line })
    }

    #[test]
    fn duplicating_adds_an_accepted_copy() {
        let dir = repo("dup");
        let mut s = open(&dir);
        s.duplicate_file(&path("b.rs"), &path("sub/c.rs"), None).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("sub/c.rs")).unwrap(), "fn b() {}\n");
        assert!(dir.join("b.rs").exists());
        assert_eq!(status(&s, "sub/c.rs", Side::New, 1), Some(MarkStatus::Accepted));
        assert_eq!(status(&s, "b.rs", Side::New, 1), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn renaming_moves_the_file_and_refuses_to_overwrite() {
        let dir = repo("rename");
        let mut s = open(&dir);
        assert!(s.rename_file(&path("b.rs"), &path("a.rs"), None).is_err());
        s.rename_file(&path("b.rs"), &path("c.rs"), None).unwrap();
        assert!(!dir.join("b.rs").exists());
        assert!(s.file(&path("c.rs")).is_some());
        assert!(s.file(&path("b.rs")).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn deleting_a_tracked_file_accepts_its_removal() {
        let dir = repo("delete");
        let mut s = open(&dir);
        s.delete_file(&path("a.rs"), None).unwrap();
        assert!(!dir.join("a.rs").exists());
        assert_eq!(status(&s, "a.rs", Side::Old, 1), Some(MarkStatus::Accepted));
        assert!(s.delete_file(&path("a.rs"), None).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
