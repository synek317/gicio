//! Which kept items belong to the project the reviewer is working on, so the Sessions view can show
//! them apart from the rest: the repository's own reviews, and the requests, review copies, clones
//! and other checkouts of the same forge project.

use super::item::{ItemKind, StoredItem};
use crate::git;
use crate::pull_request::{ForgeProject, PullRequestUrl};
use std::path::{Path, PathBuf};

pub struct CurrentProject {
    /// The repository's top level, resolved.
    root: Option<PathBuf>,
    /// The forge projects it is a clone of, and the request reviewed.
    forges: Vec<ForgeProject>,
}

impl CurrentProject {
    /// `repo`: the repository (or review copy) in use; `request`: the request reviewed or about to
    /// be. `None` when neither names a project.
    pub fn new(repo: Option<&Path>, request: Option<&PullRequestUrl>) -> Option<Self> {
        let root = repo.and_then(|r| git::toplevel(r).ok()).map(|r| canonical(r.path()));
        let mut forges = root.as_deref().map(ForgeProject::of_remotes).unwrap_or_default();
        forges.extend(request.map(ForgeProject::of_request));
        (root.is_some() || !forges.is_empty()).then_some(Self { root, forges })
    }

    /// Sets `current` on the items that belong to it. Blocking: it asks git for remotes.
    pub fn mark(&self, items: &mut [StoredItem]) {
        let found: Vec<bool> = std::thread::scope(|s| {
            let handles: Vec<_> = items.iter().map(|i| s.spawn(move || self.contains(i))).collect();
            handles.into_iter().map(|h| h.join().unwrap_or(false)).collect()
        });
        for (item, current) in items.iter_mut().zip(found) {
            item.current = current;
        }
    }

    fn contains(&self, item: &StoredItem) -> bool {
        if item.url.as_ref().is_some_and(|u| self.has(&ForgeProject::of_request(u))) {
            return true;
        }
        let Some(dir) = &item.dir else { return false };
        if self.root.as_deref() == Some(canonical(dir).as_path()) {
            return true;
        }
        // A request's review copy points where its URL does, already checked.
        item.kind != ItemKind::Request && ForgeProject::of_remotes(dir).iter().any(|p| self.has(p))
    }

    fn has(&self, project: &ForgeProject) -> bool {
        self.forges.iter().any(|f| f.same_as(project))
    }
}

fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stored::{ItemId, Location, Unsaved};
    use std::process::Command;

    fn item(kind: ItemKind, dir: Option<PathBuf>, url: Option<&str>) -> StoredItem {
        StoredItem {
            id: ItemId::local(Path::new("/x")),
            kind,
            location: Location::Home,
            title: String::new(),
            detail: None,
            url: url.map(|u| PullRequestUrl::parse(u).unwrap()),
            dir,
            paths: Vec::new(),
            size: 0,
            created: None,
            modified: None,
            progress: None,
            set_aside: false,
            unsaved: Unsaved::default(),
            used_by: Vec::new(),
            open: false,
            current: false,
        }
    }

    fn repo(dir: &Path, remote: &str) {
        std::fs::create_dir_all(dir).unwrap();
        assert!(Command::new("git").current_dir(dir).args(["init", "-q"]).status().unwrap().success());
        assert!(Command::new("git").current_dir(dir).args(["remote", "add", "origin", remote]).status().unwrap().success());
    }

    #[test]
    fn marks_the_repository_its_requests_and_other_clones_of_its_project() {
        let tmp = std::env::temp_dir().join(format!("gicio-test-current-project-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let (here, clone, other) = (tmp.join("here"), tmp.join("clone"), tmp.join("other"));
        repo(&here, "git@gitlab.com:group/app.git");
        repo(&clone, "https://gitlab.com/Group/App");
        repo(&other, "git@gitlab.com:group/lib.git");
        let project = CurrentProject::new(Some(&here), None).unwrap();
        let mut items = vec![
            item(ItemKind::Local, Some(here.clone()), None),
            item(ItemKind::Request, None, Some("https://gitlab.com/group/app/-/merge_requests/1")),
            item(ItemKind::Clone, Some(clone.clone()), None),
            item(ItemKind::Local, Some(other.clone()), None),
            item(ItemKind::Request, Some(here.clone()), Some("https://gitlab.com/group/lib/-/merge_requests/2")),
            item(ItemKind::Request, Some(clone.clone()), Some("https://github.com/group/app/pull/3")),
        ];
        project.mark(&mut items);
        assert_eq!(items.iter().map(|i| i.current).collect::<Vec<_>>(), vec![true, true, true, false, true, false]);
        std::fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn a_request_alone_names_its_project() {
        let url = PullRequestUrl::parse("https://github.com/owner/lib/pull/87").unwrap();
        let project = CurrentProject::new(None, Some(&url)).unwrap();
        let mut items = vec![item(ItemKind::Request, None, Some("https://github.com/Owner/Lib/pull/1")), item(ItemKind::Request, None, Some("https://github.com/owner/app/pull/1"))];
        project.mark(&mut items);
        assert_eq!(items.iter().map(|i| i.current).collect::<Vec<_>>(), vec![true, false]);
        assert!(CurrentProject::new(Some(Path::new("/definitely/not/a/repo")), None).is_none());
    }
}
