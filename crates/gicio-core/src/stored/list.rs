//! Everything gicio keeps on disk, measured and checked: reviews of requests (with their review
//! copies, in `~/.gicio` and where versions before kept them), gicio's clones, and the reviews of
//! the given repositories' own changes.

use super::disk_size::disk_size;
use super::found::{Found, FoundRequest};
use super::item::{ItemId, ItemKind, Location, StoredItem};
use super::roots::StorageRoots;
use super::scan_home::scan_home;
use super::scan_legacy::scan_legacy;
use super::scan_repos::{scan_repos, FoundReview};
use super::summary::ReviewSummary;
use super::unsaved::Unsaved;
use crate::domain::{GitRef, RepoRoot, Timestamp};
use crate::git;
use crate::pull_request::worktree::BASE_REF;
use crate::store::{ReviewFile, StoreKey};
use std::path::{Path, PathBuf};

/// The review open in gicio, which must not be deleted from under it.
#[derive(Debug, Clone)]
pub struct OpenReview {
    pub repo: PathBuf,
    /// The file it is kept in.
    pub file: PathBuf,
}

/// Newest first.
pub fn list(roots: &StorageRoots, repos: &[PathBuf], open: Option<&OpenReview>) -> Vec<StoredItem> {
    let mut found = Found::default();
    scan_home(roots.home.path(), &mut found);
    if let Some(legacy) = &roots.legacy {
        scan_legacy(legacy, &mut found);
    }
    let local = scan_repos(repos, |root| roots.owns(root));
    let mut items: Vec<StoredItem> = std::thread::scope(|s| {
        let requests: Vec<_> = found.requests.values().map(|r| s.spawn(move || request_item(r))).collect();
        let clones: Vec<_> = found.clones.iter().map(|(dir, at)| s.spawn(move || clone_item(dir, *at, roots))).collect();
        let local: Vec<_> = local.iter().map(|r| s.spawn(move || local_item(r))).collect();
        requests.into_iter().chain(clones).chain(local).filter_map(|h| h.join().ok()).collect()
    });
    if let Some(open) = open {
        let (repo, file) = (canonical(&open.repo), canonical(&open.file));
        for item in &mut items {
            item.open = item.paths.iter().any(|p| canonical(p) == file || (item.kind == ItemKind::Request && canonical(p) == repo));
        }
    }
    items.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.title.cmp(&b.title)));
    items
}

fn request_item(r: &FoundRequest) -> StoredItem {
    let copies: Vec<&Path> = r.copies.iter().map(|(p, _)| p.as_path()).collect();
    let summary_file = r.progress.clone().or_else(|| copies.iter().find_map(|c| progress_in_copy(c)));
    let summary = summary_file.as_deref().map(ReviewSummary::read).unwrap_or_default();
    let mut paths: Vec<PathBuf> = r.copies.iter().map(|(p, _)| p.clone()).collect();
    paths.extend(r.progress.clone());
    paths.extend(r.set_aside.iter().cloned());
    let unsaved = copies.iter().map(|c| Unsaved::of_review_copy(c)).fold(Unsaved::default(), |a, b| Unsaved { uncommitted: a.uncommitted + b.uncommitted, unpushed: a.unpushed + b.unpushed, unknown: a.unknown || b.unknown });
    let location = r.copies.first().map(|(_, at)| *at).unwrap_or(Location::Home);
    let modified = summary_file.iter().chain(r.set_aside.iter()).map(PathBuf::as_path).chain(copies.iter().copied()).filter_map(Timestamp::modified).chain(summary.updated_at).max();
    let created = summary.created_at.or_else(|| paths.iter().filter_map(|p| Timestamp::created(p)).min());
    StoredItem {
        id: ItemId::request(&r.key.id()),
        kind: ItemKind::Request,
        location,
        title: r.key.label(),
        detail: summary.pull_request.as_ref().and_then(|p| p.title.clone()),
        url: summary.pull_request.map(|p| p.url).or_else(|| r.key.url()),
        dir: copies.first().map(|c| c.to_path_buf()),
        size: paths.iter().map(|p| disk_size(p)).sum(),
        created,
        modified,
        progress: summary.progress,
        set_aside: copies.is_empty() && r.progress.is_none(),
        unsaved,
        used_by: Vec::new(),
        open: false,
        current: false,
        paths,
    }
}

/// Versions before kept the progress in the review copy's own git directory.
fn progress_in_copy(copy: &Path) -> Option<PathBuf> {
    let root = RepoRoot::new(copy.to_path_buf()).ok()?;
    let file = ReviewFile::in_repo(&root, &StoreKey::for_base(&GitRef::new(BASE_REF).ok()?)).ok()?;
    file.exists().then(|| file.path().to_path_buf())
}

fn clone_item(dir: &Path, location: Location, roots: &StorageRoots) -> StoredItem {
    StoredItem {
        id: ItemId::clone_of(dir),
        kind: ItemKind::Clone,
        location,
        title: clone_name(dir, roots),
        detail: None,
        url: None,
        dir: Some(dir.to_path_buf()),
        paths: vec![dir.to_path_buf()],
        size: disk_size(dir),
        created: Timestamp::created(dir),
        modified: Timestamp::modified(&dir.join(".git/FETCH_HEAD")).or_else(|| Timestamp::modified(dir)),
        progress: None,
        set_aside: false,
        unsaved: Unsaved::of_clone(dir),
        used_by: review_copies_of(dir),
        open: false,
        current: false,
    }
}

/// `host/group/project`: where it is in gicio's directory.
fn clone_name(dir: &Path, roots: &StorageRoots) -> String {
    let mut bases = vec![roots.home.path().to_path_buf()];
    bases.extend(roots.legacy.as_ref().map(|l| l.clones()));
    let rel = bases.iter().find_map(|b| dir.strip_prefix(b).ok()).unwrap_or(dir);
    rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/")
}

/// The worktrees made from the clone that are still there.
pub fn review_copies_of(clone: &Path) -> Vec<PathBuf> {
    let Ok(list) = git::git_str(clone, &["worktree", "list", "--porcelain"]) else { return Vec::new() };
    let own = canonical(clone);
    list.lines().filter_map(|l| l.strip_prefix("worktree ")).map(PathBuf::from).filter(|p| canonical(p) != own && p.exists()).collect()
}

fn local_item(r: &FoundReview) -> StoredItem {
    let summary = ReviewSummary::read(&r.file);
    let scope = match summary.base_ref.as_deref() {
        Some("HEAD") => "uncommitted changes".to_string(),
        Some(base) => format!("since {base}"),
        None => "review".to_string(),
    };
    StoredItem {
        id: ItemId::local(&r.file),
        kind: ItemKind::Local,
        location: Location::Repository,
        title: r.repo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| r.repo.display().to_string()),
        detail: Some(scope),
        url: None,
        dir: Some(r.repo.clone()),
        paths: vec![r.file.clone()],
        size: disk_size(&r.file),
        created: summary.created_at.or_else(|| Timestamp::created(&r.file)),
        modified: Timestamp::modified(&r.file).into_iter().chain(summary.updated_at).max(),
        progress: summary.progress,
        set_aside: r.set_aside,
        unsaved: Unsaved::default(),
        used_by: Vec::new(),
        open: false,
        current: false,
    }
}

fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pull_request::{GicioHome, LegacyDirs};

    #[test]
    fn names_clones_after_their_project() {
        // Absolute on every platform (`/Users/me` is not on Windows).
        let (me, data) = (std::env::temp_dir().join("me"), std::env::temp_dir().join("data"));
        let roots = StorageRoots::new(GicioHome::in_home(&me).unwrap(), Some(LegacyDirs::new(data.clone())));
        assert_eq!(clone_name(&me.join(".gicio/gitlab.com/g/sub/p"), &roots), "gitlab.com/g/sub/p");
        assert_eq!(clone_name(&data.join("clones/github.com/o/r"), &roots), "github.com/o/r");
    }
}
