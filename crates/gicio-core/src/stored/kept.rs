//! The reviews kept for one review file (one request, or one repository's changes since one base):
//! the review continued by default and the ones moved aside when a review was started fresh next to
//! it. Shown when a review is started, so the reviewer can continue any of them, or start anew with
//! or without them.

use super::removal::Removal;
use super::roots::StorageRoots;
use super::summary::{ReviewProgress, ReviewSummary};
use crate::domain::Timestamp;
use crate::store::{self, ReviewFile};
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Names a kept review by its file name. Acting on one lists again and goes by what is found, so a
/// name never leads to a file that is not one of the reviews kept for the review file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct KeptName(String);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptReview {
    pub name: KeptName,
    pub path: PathBuf,
    /// Moved aside when a review was started fresh; continuing it moves the current one aside.
    pub set_aside: bool,
    pub created: Option<Timestamp>,
    /// The last save.
    pub modified: Option<Timestamp>,
    pub progress: Option<ReviewProgress>,
    pub discussions: usize,
}

/// The review in `file` first (if there is one), then the ones moved aside, the newest first.
pub fn kept(file: &ReviewFile) -> Vec<KeptReview> {
    let mut found: Vec<KeptReview> = file.exists().then(|| describe(file.path(), false)).into_iter().collect();
    let mut aside: Vec<KeptReview> = set_aside_next_to(file).iter().map(|p| describe(p, true)).collect();
    aside.sort_by_key(|a| std::cmp::Reverse(a.modified));
    found.extend(aside);
    found
}

/// Makes the kept review `name` the one in `file`, which opening the review then continues.
pub fn continue_kept(file: &ReviewFile, name: &KeptName) -> Result<()> {
    match find(file, name)? {
        KeptReview { set_aside: false, .. } => Ok(()),
        review => store::bring_back(file, &review.path),
    }
}

/// Deletes the kept reviews `names` (only their files: a request's review copy stays).
pub fn discard(roots: &StorageRoots, file: &ReviewFile, names: &[KeptName]) -> Result<()> {
    let found: Vec<KeptReview> = names.iter().map(|n| find(file, n)).collect::<Result<_>>()?;
    for review in found {
        let removal = if roots.owns(&review.path) { Removal::owned(roots, &review.path)? } else { Removal::review_file(&review.path)? };
        removal.remove()?;
    }
    Ok(())
}

fn find(file: &ReviewFile, name: &KeptName) -> Result<KeptReview> {
    match kept(file).into_iter().find(|r| &r.name == name) {
        Some(review) => Ok(review),
        None => bail!("the kept review {} is no longer there", name.0),
    }
}

fn describe(path: &Path, set_aside: bool) -> KeptReview {
    let summary = ReviewSummary::read(path);
    KeptReview {
        name: KeptName(path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
        path: path.to_path_buf(),
        set_aside,
        created: summary.created_at.or_else(|| Timestamp::created(path)),
        modified: summary.updated_at.or_else(|| Timestamp::modified(path)),
        progress: summary.progress,
        discussions: summary.discussions,
    }
}

/// `review-uncommitted.1700000000.json` next to `review-uncommitted.json` (see `store::archive`).
fn set_aside_next_to(file: &ReviewFile) -> Vec<PathBuf> {
    let (Some(dir), Some(stem)) = (file.path().parent(), file.path().file_stem().map(|s| s.to_string_lossy().into_owned())) else { return Vec::new() };
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|k| k.is_file()))
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_prefix(stem.as_str()).and_then(|r| r.strip_prefix('.')).and_then(|r| r.strip_suffix(".json")).is_some_and(is_stamp)
        })
        .map(|e| e.path())
        .collect()
}

/// A Unix time in seconds: a base like `v1.2` (`review-since-v1.2.json`, next to
/// `review-since-v1.json`) has no such long number.
fn is_stamp(s: &str) -> bool {
    s.len() >= 9 && s.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull_request::GicioHome;

    fn write(path: &Path, json: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, json).unwrap();
    }

    fn names(file: &ReviewFile) -> Vec<String> {
        kept(file).into_iter().map(|r| r.name.0).collect()
    }

    #[test]
    fn lists_continues_and_discards_the_reviews_kept_for_one_file() {
        let base = std::env::temp_dir().join(format!("gicio-test-kept-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let dir = base.join(".gicio/github.com/o");
        let file = ReviewFile::new(dir.join("r@pr-1.json")).unwrap();
        write(file.path(), r#"{"createdAt":3000,"updatedAt":4000,"marks":[1],"lineSignature":[1,2],"threads":[{}]}"#);
        write(&dir.join("r@pr-1.1700000000.json"), r#"{"createdAt":1000,"updatedAt":2000}"#);
        write(&dir.join("r@pr-1.1700000500.json"), r#"{"createdAt":1500,"updatedAt":2500}"#);
        for other in ["r@pr-12.json", "r@pr-1.json.tmp", "r@pr-1.x.json", "r@pr-10.1700000000.json"] {
            write(&dir.join(other), "{}");
        }
        assert_eq!(names(&file), ["r@pr-1.json", "r@pr-1.1700000500.json", "r@pr-1.1700000000.json"]);
        let current = &kept(&file)[0];
        assert_eq!((current.created.map(Timestamp::millis), current.modified.map(Timestamp::millis)), (Some(3000), Some(4000)));
        assert_eq!((current.progress.map(|p| p.marked), current.discussions, current.set_aside), (Some(1), 1, false));

        // Continuing one moved aside moves the current one aside: all three are still there.
        continue_kept(&file, &KeptName("r@pr-1.1700000000.json".into())).unwrap();
        assert_eq!(kept(&file)[0].created.map(Timestamp::millis), Some(1000));
        assert_eq!(kept(&file).len(), 3);
        assert!(continue_kept(&file, &KeptName("r@pr-12.json".into())).is_err(), "not kept for this file");

        let roots = StorageRoots::new(GicioHome::in_home(&base).unwrap(), None);
        let all: Vec<KeptName> = kept(&file).into_iter().map(|r| r.name).collect();
        discard(&roots, &file, &all).unwrap();
        assert!(kept(&file).is_empty() && dir.join("r@pr-12.json").exists());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn a_longer_base_is_not_a_review_moved_aside() {
        let dir = std::env::temp_dir().join(format!("gicio-test-kept-base-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = ReviewFile::new(dir.join("review-since-v1.json")).unwrap();
        write(&dir.join("review-since-v1.2.json"), "{}");
        write(&dir.join("review-since-v1.1700000000.json"), "{}");
        assert_eq!(names(&file), ["review-since-v1.1700000000.json"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
