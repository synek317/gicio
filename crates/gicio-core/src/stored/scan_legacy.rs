//! Finds what versions before `~/.gicio` left in the app's data directory: review copies under
//! `pull-requests/` (worktrees named `Project-mr-12`) and clones under `clones/`.

use super::found::Found;
use super::item::Location;
use super::request_key::RequestKey;
use crate::pull_request::LegacyDirs;
use std::path::Path;

const MAX_DEPTH: usize = 12;

pub fn scan_legacy(dirs: &LegacyDirs, found: &mut Found) {
    let copies = dirs.review_copies();
    visit(&copies, 0, &mut |path| match path.strip_prefix(&copies).ok().and_then(RequestKey::from_legacy) {
        Some(key) => {
            found.add_legacy_copy(key, path.to_path_buf());
            true
        }
        None => false,
    });
    visit(&dirs.clones(), 0, &mut |path| {
        let clone = path.join(".git").is_dir();
        if clone {
            found.clones.push((path.to_path_buf(), Location::Legacy));
        }
        clone
    });
}

/// Calls `take` with every directory until it takes one (then its insides are not visited).
fn visit(dir: &Path, depth: usize, take: &mut dyn FnMut(&Path) -> bool) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        if !entry.file_type().is_ok_and(|k| k.is_dir()) {
            continue;
        }
        let path = entry.path();
        if !take(&path) && depth < MAX_DEPTH {
            visit(&path, depth + 1, take);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_old_copies_and_clones() {
        let data = std::env::temp_dir().join(format!("gicio-test-scan-legacy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let copy = data.join("pull-requests/gitlab.com/G/Proj/Proj-mr-7");
        std::fs::create_dir_all(&copy).unwrap();
        std::fs::write(copy.join(".git"), "gitdir: x").unwrap();
        std::fs::create_dir_all(data.join("pull-requests/gitlab.com/G/Proj/notes")).unwrap();
        let clone = data.join("clones/gitlab.com/G/Proj");
        std::fs::create_dir_all(clone.join(".git")).unwrap();

        let mut found = Found::default();
        scan_legacy(&LegacyDirs::new(data.clone()), &mut found);
        assert_eq!(found.clones, vec![(clone, Location::Legacy)]);
        assert_eq!(found.requests["gitlab.com/g/proj@mr-7"].copies, vec![(copy, Location::Legacy)]);
        assert_eq!(found.requests.len(), 1);
        std::fs::remove_dir_all(&data).unwrap();
    }
}
