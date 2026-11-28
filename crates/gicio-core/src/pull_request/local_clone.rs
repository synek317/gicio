//! A local clone of the request's project to fetch it into: one the reviewer already has, or else
//! gicio's own.

use super::remote::{self, RemoteName};
use super::PullRequestUrl;
use crate::domain::RepoRoot;
use crate::git;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub struct LocalClone {
    pub root: RepoRoot,
    /// The remote that points at the request's project.
    pub remote: RemoteName,
}

/// The first of `candidates` (repositories the reviewer opened before) that has a remote pointing
/// at the project; else gicio's own clone under `clones`, made on first use. That one is partial
/// (file contents are downloaded as they are needed) and has nothing checked out.
pub fn find_or_clone(pr: &PullRequestUrl, candidates: &[PathBuf], clones: &Path) -> Result<LocalClone> {
    for candidate in candidates {
        if let Ok(root) = git::toplevel(candidate)
            && let Some(remote) = remote::find(&root, pr)
        {
            return Ok(LocalClone { root, remote });
        }
    }
    let dir = clones.join(pr.host().dir()).join(pr.project().dir());
    if !dir.join(".git").exists() {
        let parent = dir.parent().context("no directory for the clone")?;
        std::fs::create_dir_all(parent).with_context(|| format!("cannot create {}", parent.display()))?;
        let name = dir.file_name().context("no directory for the clone")?.to_string_lossy().into_owned();
        git::git_network(parent, &["clone", "-q", "--no-checkout", "--filter=blob:none", &pr.clone_url(), &name])
            .with_context(|| format!("cannot clone {} (open a local clone of it first, then paste the URL again)", pr.project_url()))?;
    }
    let root = RepoRoot::new(dir)?;
    let remote = remote::find(&root, pr).with_context(|| format!("{} no longer points at {}", root.path().display(), pr.project_url()))?;
    Ok(LocalClone { root, remote })
}
