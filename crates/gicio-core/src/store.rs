//! Persists review state under `.git/gicio/`, one file per review scope: uncommitted changes,
//! or everything since a given ref. The base commit may move (commits, rebases) and the review
//! carries over. Reviews of pull and merge requests are kept in a file of their own instead (see
//! `pull_request::GicioHome`), so their review copy may be made again from any clone.

use crate::domain::{CommitId, GitRef, RepoRoot, Timestamp};
use crate::git;
use crate::review::ReviewState;
use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// File-name-safe identity of what is reviewed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreKey(String);

impl StoreKey {
    pub fn for_base(base: &GitRef) -> Self {
        if base.as_str() == "HEAD" {
            return Self("uncommitted".into());
        }
        let safe: String = base.as_str().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '.' { c } else { '_' }).collect();
        Self(format!("since-{safe}"))
    }
}

/// The file a review is kept in: an absolute path to a `.json` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFile(PathBuf);

impl ReviewFile {
    pub fn new(path: PathBuf) -> Result<Self> {
        if !path.is_absolute() || path.extension().is_none_or(|e| e != "json") {
            bail!("not an absolute path to a .json file: {}", path.display());
        }
        Ok(Self(path))
    }

    /// The review of scope `key` in the git directory of `root`.
    pub fn in_repo(root: &RepoRoot, key: &StoreKey) -> Result<Self> {
        Self::new(git::git_dir(root)?.join("gicio").join(format!("review-{}.json", key.0)))
    }

    /// Where versions before per-scope keys kept the review of `base`.
    pub fn legacy(root: &RepoRoot, base: &CommitId) -> Result<Self> {
        Self::new(git::git_dir(root)?.join("gicio").join(format!("review-{}.json", base.short())))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn exists(&self) -> bool {
        self.0.exists()
    }
}

pub fn load(file: &ReviewFile) -> Result<Option<ReviewState>> {
    if !file.exists() {
        return Ok(None);
    }
    let path = file.path();
    let bytes = std::fs::read(path).with_context(|| format!("cannot read the saved review {}", path.display()))?;
    Ok(Some(serde_json::from_slice(&bytes).with_context(|| format!("the saved review {} is not valid", path.display()))?))
}

/// The review as written: with when it was saved, which only a listing of kept reviews reads.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Saved<'a> {
    #[serde(flatten)]
    state: &'a ReviewState,
    updated_at: Timestamp,
}

pub fn save(file: &ReviewFile, state: &ReviewState) -> Result<()> {
    let path = file.path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    let saved = Saved { state, updated_at: Timestamp::now() };
    std::fs::write(&tmp, serde_json::to_vec_pretty(&saved)?).with_context(|| format!("cannot write {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("cannot move {} to {}", tmp.display(), path.display()))?;
    Ok(())
}

/// Moves a review aside (kept, not deleted) and returns where it went: next to it, named after when
/// (`review-uncommitted.1700000000.json`). Never over another review moved aside.
pub fn archive(file: &ReviewFile) -> Result<Option<PathBuf>> {
    if !file.exists() {
        return Ok(None);
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let to = (now..).map(|stamp| file.path().with_extension(format!("{stamp}.json"))).find(|p| !p.exists()).context("no free name to move the review aside")?;
    std::fs::rename(file.path(), &to).with_context(|| format!("cannot move {} to {}", file.path().display(), to.display()))?;
    Ok(Some(to))
}

/// Continues a review moved aside: the review kept in `file` now (if any) is moved aside in its
/// place, so neither is lost.
pub fn bring_back(file: &ReviewFile, set_aside: &Path) -> Result<()> {
    archive(file)?;
    std::fs::rename(set_aside, file.path()).with_context(|| format!("cannot move {} to {}", set_aside.display(), file.path().display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_files_are_absolute_json_paths() {
        let abs = std::env::temp_dir().join("a@mr-1.json");
        assert_eq!(ReviewFile::new(abs.clone()).unwrap().path(), abs);
        assert!(ReviewFile::new(PathBuf::from("a.json")).is_err());
        assert!(ReviewFile::new(std::env::temp_dir().join("a")).is_err());
    }

    #[test]
    fn moving_aside_and_back_loses_nothing() {
        let dir = std::env::temp_dir().join(format!("gicio-test-store-aside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = ReviewFile::new(dir.join("review-uncommitted.json")).unwrap();
        std::fs::write(file.path(), "first").unwrap();
        let first = archive(&file).unwrap().unwrap();
        std::fs::write(file.path(), "second").unwrap();
        let second = archive(&file).unwrap().unwrap();
        assert_ne!(first, second, "moved aside twice in the same second");
        assert_eq!(archive(&file).unwrap(), None);
        std::fs::write(file.path(), "third").unwrap();
        bring_back(&file, &first).unwrap();
        assert_eq!(std::fs::read_to_string(file.path()).unwrap(), "first");
        let mut kept: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap()).collect();
        kept.sort();
        assert_eq!(kept, ["first", "second", "third"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
