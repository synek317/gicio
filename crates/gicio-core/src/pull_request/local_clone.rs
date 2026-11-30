//! A local clone of the request's project to fetch it into: the one its review copy belongs to,
//! else one the reviewer already has, else gicio's own.

use super::remote::{self, RemoteName};
use super::{worktree, PullRequestDirs, PullRequestUrl};
use crate::domain::RepoRoot;
use crate::git;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub struct LocalClone {
    pub root: RepoRoot,
    /// The remote that points at the request's project.
    pub remote: RemoteName,
}

/// The first clone of the project among: the one the review copy in `review_copy` belongs to (only
/// it can check out what is fetched), `candidates` (the current directory first, then repositories
/// the reviewer opened before), gicio's own clone, the clone of versions before `~/.gicio`. Without
/// any, gicio clones the project into `~/.gicio`: partially (file contents are downloaded as they
/// are needed) and with nothing checked out.
pub fn find_or_clone(pr: &PullRequestUrl, review_copy: &Path, candidates: &[PathBuf], dirs: &PullRequestDirs) -> Result<LocalClone> {
    let owner = worktree::owner(review_copy).map(|r| r.path().to_path_buf());
    let own = dirs.home.clone_dir(pr);
    let old = dirs.legacy.as_ref().map(|l| l.clone_dir(pr));
    for candidate in owner.iter().chain(candidates).chain([&own]).chain(old.iter()) {
        if let Ok(root) = git::toplevel(candidate)
            && let Some(remote) = remote::find(&root, pr)
        {
            return Ok(LocalClone { root, remote });
        }
    }
    clone(pr, &own)
}

fn clone(pr: &PullRequestUrl, dir: &Path) -> Result<LocalClone> {
    if !dir.join(".git").exists() {
        let parent = dir.parent().context("no directory for the clone")?;
        std::fs::create_dir_all(parent).with_context(|| format!("cannot create {}", parent.display()))?;
        let name = dir.file_name().context("no directory for the clone")?.to_string_lossy().into_owned();
        git::git_network(parent, &["clone", "-q", "--no-checkout", "--filter=blob:none", &pr.clone_url(), &name])
            .with_context(|| format!("cannot clone {} (open a local clone of it first, then paste the URL again)", pr.project_url()))?;
    }
    let root = RepoRoot::new(dir.to_path_buf())?;
    let remote = remote::find(&root, pr).with_context(|| format!("{} no longer points at {}", root.path().display(), pr.project_url()))?;
    Ok(LocalClone { root, remote })
}
