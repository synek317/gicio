//! The review copy of a request: a git worktree of the local clone with the request's latest
//! commit checked out (detached, so no branch is added to the clone). Reviewing, the AI's fixes and
//! the reviewer's own edits all happen there, never in the reviewer's checkout.

use super::fetch::Fetched;
use crate::domain::{GitRef, RepoRoot};
use crate::git;
use anyhow::{bail, Context, Result};
use std::path::Path;

/// A ref of the worktree alone (git keeps `refs/worktree/*` per worktree) marking where the
/// review starts: the commit the request branched off. Being a ref, the review keeps its saved
/// progress when the request gets new commits or is updated with its target branch.
const BASE_REF: &str = "refs/worktree/gicio-base";

pub struct Checkout {
    pub root: RepoRoot,
    pub base: GitRef,
    /// Why the copy still shows an older version of the request.
    pub warning: Option<String>,
}

pub fn check_out(source: &RepoRoot, dir: &Path, fetched: &Fetched, label: &str) -> Result<Checkout> {
    let head = fetched.head.as_str();
    let warning = match existing(dir) {
        Some(root) if git::resolve_commit(&root, &GitRef::new("HEAD")?)? == fetched.head => None,
        Some(root) if has_local_changes(&root)? => Some(format!(
            "{label} has new commits, but its review copy has changes that are not committed (yours or the AI's), so the review still shows the previous version. To see the new one, commit or drop them in {} and open the URL again.",
            dir.display()
        )),
        Some(root) => {
            git::git_network(root.path(), &["checkout", "-q", "--detach", head])?;
            None
        }
        None => {
            if dir.read_dir().is_ok_and(|mut d| d.next().is_some()) {
                bail!("{} is in the way: it should hold the review copy of {label}", dir.display());
            }
            // Forget review copies whose directories were deleted, so this one can take their place.
            git::git(source.path(), &["worktree", "prune"])?;
            let parent = dir.parent().context("no directory for the review copy")?;
            std::fs::create_dir_all(parent).with_context(|| format!("cannot create {}", parent.display()))?;
            git::git_network(source.path(), &["worktree", "add", "-q", "--detach", &dir.to_string_lossy(), head])?;
            None
        }
    };
    let root = git::toplevel(dir)?;
    if warning.is_none() {
        git::git(root.path(), &["update-ref", BASE_REF, fetched.base.as_str()])?;
        // In a partial clone this downloads the old versions of the changed files in one go,
        // instead of one by one as the review reads them.
        let _ = git::git_network(root.path(), &["diff", "--numstat", fetched.base.as_str(), "HEAD"]);
    }
    Ok(Checkout { root, base: GitRef::new(BASE_REF)?, warning })
}

/// The worktree in `dir`, when it is one (and not just a directory inside some other repository).
fn existing(dir: &Path) -> Option<RepoRoot> {
    let root = git::toplevel(dir).ok()?;
    let same = std::fs::canonicalize(root.path()).ok()? == std::fs::canonicalize(dir).ok()?;
    same.then_some(root)
}

fn has_local_changes(root: &RepoRoot) -> Result<bool> {
    Ok(!git::git(root.path(), &["status", "--porcelain"])?.is_empty())
}
