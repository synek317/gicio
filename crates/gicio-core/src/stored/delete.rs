//! Cleaning up: deletes the listed items the reviewer chose, going by a fresh listing, so only what
//! is found as gicio's is deleted and nothing is deleted on the strength of an old look.

use super::item::{ItemId, ItemKind, StoredItem};
use super::list::{list, review_copies_of, OpenReview};
use super::removal::{remove_empty_parents, Removal};
use super::roots::StorageRoots;
use crate::git;
use crate::pull_request::worktree;
use anyhow::{bail, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Deleted {
    pub deleted: Vec<ItemId>,
    /// Bytes.
    pub freed: u64,
    pub failed: Vec<NotDeleted>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotDeleted {
    pub id: ItemId,
    pub title: String,
    pub reason: String,
}

/// What to delete, and which of them the reviewer agreed to lose unsaved work with (anything else
/// found with such work now is kept).
pub struct Request<'a> {
    pub ids: &'a [ItemId],
    pub accept_unsaved: &'a [ItemId],
}

pub fn delete(roots: &StorageRoots, repos: &[PathBuf], open: Option<&OpenReview>, request: Request<'_>) -> Deleted {
    let items = list(roots, repos, open);
    let mut report = Deleted::default();
    for id in request.ids.iter().filter(|id| !items.iter().any(|i| &i.id == *id)) {
        report.failed.push(NotDeleted { id: id.clone(), title: String::new(), reason: "it is no longer there".into() });
    }
    // Clones last: their review copies may go first.
    let mut chosen: Vec<&StoredItem> = items.iter().filter(|i| request.ids.contains(&i.id)).collect();
    chosen.sort_by_key(|i| i.kind == ItemKind::Clone);
    for item in chosen {
        match delete_item(roots, item, request.accept_unsaved.contains(&item.id)) {
            Ok(()) => {
                report.deleted.push(item.id.clone());
                report.freed += item.size;
            }
            Err(e) => report.failed.push(NotDeleted { id: item.id.clone(), title: item.title.clone(), reason: format!("{e:#}") }),
        }
    }
    report
}

fn delete_item(roots: &StorageRoots, item: &StoredItem, accept_unsaved: bool) -> Result<()> {
    if item.open {
        bail!("it is the review open in gicio now");
    }
    if item.kind == ItemKind::Clone
        && let Some(copy) = item.dir.as_deref().map(review_copies_of).unwrap_or_default().first()
    {
        bail!("review copies made from it are still there ({}); delete them first", copy.display());
    }
    if item.unsaved.any() && !accept_unsaved {
        bail!("it has work that is not saved anywhere else; look at it again before deleting");
    }
    match item.kind {
        ItemKind::Local => item.paths.iter().try_for_each(|p| Removal::review_file(p)?.remove()),
        ItemKind::Request | ItemKind::Clone => item.paths.iter().try_for_each(|p| delete_owned(roots, p)),
    }
}

/// A review copy is also forgotten by the clone it was made from (which may be the reviewer's
/// own: only gicio's worktree entry goes, the clone stays as it is).
fn delete_owned(roots: &StorageRoots, path: &Path) -> Result<()> {
    let removal = Removal::owned(roots, path)?;
    let owner = worktree::owner(path).filter(|o| o.path() != path);
    removal.remove()?;
    if let Some(owner) = owner {
        let _ = git::git(owner.path(), &["worktree", "prune"]);
    }
    remove_empty_parents(roots, path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull_request::GicioHome;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let ok = Command::new("git").current_dir(dir).args(["-c", "user.email=t@t", "-c", "user.name=t"]).args(args).status().unwrap().success();
        assert!(ok, "git {args:?}");
    }

    /// The reviewer's own clone with a review copy in `~/.gicio`, a review of its own changes, and
    /// gicio's clone of another project with a review copy of its own.
    fn setup() -> (PathBuf, StorageRoots, PathBuf) {
        let base = std::env::temp_dir().join(format!("gicio-test-delete-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let mine = base.join("mine");
        std::fs::create_dir_all(&mine).unwrap();
        git(&mine, &["init", "-q"]);
        git(&mine, &["commit", "-q", "--allow-empty", "-m", "x"]);
        std::fs::create_dir_all(mine.join(".git/gicio")).unwrap();
        std::fs::write(mine.join(".git/gicio/review-uncommitted.json"), r#"{"baseRef":"HEAD"}"#).unwrap();
        let gicio = base.join(".gicio");
        std::fs::create_dir_all(gicio.join("github.com/o")).unwrap();
        git(&mine, &["worktree", "add", "-q", "--detach", gicio.join("github.com/o/r@pr-1").to_str().unwrap()]);
        std::fs::write(gicio.join("github.com/o/r@pr-1.json"), r#"{"marks":[1],"lineSignature":[1,2]}"#).unwrap();
        let theirs = gicio.join("gitlab.com/g/p");
        std::fs::create_dir_all(&theirs).unwrap();
        git(&theirs, &["init", "-q"]);
        git(&theirs, &["commit", "-q", "--allow-empty", "-m", "x"]);
        // As if fetched: a remote has the commit, so the clone holds nothing of its own.
        git(&theirs, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&theirs, &["worktree", "add", "-q", "--detach", gicio.join("gitlab.com/g/p@mr-2").to_str().unwrap()]);
        (base.clone(), StorageRoots::new(GicioHome::in_home(&base).unwrap(), None), mine)
    }

    fn id(items: &[StoredItem], kind: ItemKind, title: &str) -> ItemId {
        items.iter().find(|i| i.kind == kind && i.title.contains(title)).unwrap().id.clone()
    }

    #[test]
    fn lists_and_deletes_only_what_gicio_made() {
        let (base, roots, mine) = setup();
        let repos = vec![mine.clone()];
        let items = list(&roots, &repos, None);
        assert_eq!(items.len(), 4, "{items:#?}");
        let pr = items.iter().find(|i| i.kind == ItemKind::Request && i.title == "o/r PR #1").unwrap();
        assert_eq!(pr.progress.map(|p| (p.marked, p.total)), Some((1, 2)));
        assert!(pr.size > 0 && !pr.unsaved.any());
        let clone = items.iter().find(|i| i.kind == ItemKind::Clone).unwrap();
        assert_eq!(clone.title, "gitlab.com/g/p");
        assert_eq!(clone.used_by.len(), 1);

        // A clone in use stays; its review copy can go first in the same request.
        let clone_id = id(&items, ItemKind::Clone, "g/p");
        let report = delete(&roots, &repos, None, Request { ids: std::slice::from_ref(&clone_id), accept_unsaved: &[] });
        assert!(report.deleted.is_empty() && report.failed[0].reason.contains("review copies"));
        let both = [clone_id, id(&items, ItemKind::Request, "g/p MR !2")];
        let report = delete(&roots, &repos, None, Request { ids: &both, accept_unsaved: &[] });
        assert_eq!(report.deleted.len(), 2, "{:?}", report.failed);
        assert!(!base.join(".gicio/gitlab.com").exists());

        // Unsaved work is kept unless the reviewer accepted losing it.
        let copy = base.join(".gicio/github.com/o/r@pr-1");
        std::fs::write(copy.join("edit.rs"), "x").unwrap();
        let pr_id = id(&items, ItemKind::Request, "o/r PR #1");
        let report = delete(&roots, &repos, None, Request { ids: std::slice::from_ref(&pr_id), accept_unsaved: &[] });
        assert!(report.deleted.is_empty() && copy.exists());
        let open = OpenReview { repo: copy.clone(), file: base.join(".gicio/github.com/o/r@pr-1.json") };
        let report = delete(&roots, &repos, Some(&open), Request { ids: std::slice::from_ref(&pr_id), accept_unsaved: std::slice::from_ref(&pr_id) });
        assert!(report.failed[0].reason.contains("open"));
        let report = delete(&roots, &repos, None, Request { ids: std::slice::from_ref(&pr_id), accept_unsaved: std::slice::from_ref(&pr_id) });
        assert_eq!(report.deleted, vec![pr_id]);
        assert!(!copy.exists() && !base.join(".gicio/github.com/o/r@pr-1.json").exists());
        let worktrees = Command::new("git").current_dir(&mine).args(["worktree", "list"]).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&worktrees.stdout).lines().count(), 1, "the reviewer's clone forgot the copy");

        let local = id(&items, ItemKind::Local, "mine");
        let report = delete(&roots, &repos, None, Request { ids: std::slice::from_ref(&local), accept_unsaved: &[] });
        assert_eq!(report.deleted.len(), 1);
        assert!(mine.join(".git/HEAD").exists() && !mine.join(".git/gicio/review-uncommitted.json").exists());
        assert!(list(&roots, &repos, None).is_empty());
        std::fs::remove_dir_all(&base).unwrap();
    }
}
