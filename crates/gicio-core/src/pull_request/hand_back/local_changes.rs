//! What the reviewer (or the AI) changed in the review copy on top of the request's latest commit,
//! and committing all of it.

use crate::domain::{CommitId, CommitMessage, FilePath, GitRef, RepoRoot};
use crate::git::{self, ChangeKind};
use anyhow::Result;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LocalChangeKind {
    Added,
    Modified,
    Deleted,
    Renamed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalChange {
    pub path: FilePath,
    /// The name in the checked out commit, when it was renamed.
    pub old_path: Option<FilePath>,
    pub kind: LocalChangeKind,
}

pub fn head(root: &RepoRoot) -> Result<CommitId> {
    git::resolve_commit(root, &GitRef::new("HEAD")?)
}

/// Every file that differs from the checked out commit, untracked ones too.
pub fn list(root: &RepoRoot) -> Result<Vec<LocalChange>> {
    let files = git::changed_files(root, &head(root)?)?;
    Ok(files
        .into_iter()
        .map(|f| LocalChange {
            path: f.path,
            old_path: f.old_path,
            kind: match f.kind {
                ChangeKind::Added => LocalChangeKind::Added,
                ChangeKind::Modified => LocalChangeKind::Modified,
                ChangeKind::Deleted => LocalChangeKind::Deleted,
                ChangeKind::Renamed => LocalChangeKind::Renamed,
            },
        })
        .collect())
}

/// Commits everything in the working tree (what the index held before does not matter: in a
/// request's review it is relative to where the request branched off, not to its latest commit).
pub fn commit_all(root: &RepoRoot, message: &CommitMessage) -> Result<CommitId> {
    git::git(root.path(), &["add", "-A"])?;
    git::commit(root, message)?;
    head(root)
}

/// Takes back a commit that could not be pushed: its changes are uncommitted again, as before.
pub fn uncommit(root: &RepoRoot, to: &CommitId) -> Result<()> {
    git::git(root.path(), &["reset", "-q", "--soft", to.as_str()])?;
    git::unstage_all(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::process::Command;

    fn run(dir: &Path, args: &[&str]) {
        assert!(Command::new("git").current_dir(dir).args(args).status().unwrap().success(), "git {args:?}");
    }

    #[test]
    fn commits_everything_and_takes_it_back() {
        let dir = std::env::temp_dir().join(format!("gicio-test-hand-back-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        run(&dir, &["init", "-q"]);
        run(&dir, &["config", "user.email", "t@t"]);
        run(&dir, &["config", "user.name", "t"]);
        std::fs::write(dir.join("a.rs"), "a\n").unwrap();
        run(&dir, &["add", "."]);
        run(&dir, &["commit", "-qm", "pr"]);
        let root = git::toplevel(&dir).unwrap();
        let before = head(&root).unwrap();
        assert!(list(&root).unwrap().is_empty());

        std::fs::write(dir.join("a.rs"), "a\nb\n").unwrap();
        std::fs::write(dir.join("new.rs"), "n\n").unwrap();
        let changes = list(&root).unwrap();
        assert_eq!(changes.iter().map(|c| (c.path.as_str(), c.kind)).collect::<Vec<_>>(), vec![("a.rs", LocalChangeKind::Modified), ("new.rs", LocalChangeKind::Added)]);

        let after = commit_all(&root, &CommitMessage::new("review fixes").unwrap()).unwrap();
        assert_ne!(after, before);
        assert!(list(&root).unwrap().is_empty());

        uncommit(&root, &before).unwrap();
        assert_eq!(head(&root).unwrap(), before);
        assert_eq!(list(&root).unwrap().len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
