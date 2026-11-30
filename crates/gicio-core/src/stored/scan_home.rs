//! Finds what `~/.gicio` holds: review copies and progress named after requests
//! (`project@mr-12`, `project@mr-12.json`), and gicio's clones of projects (any other directory
//! with a `.git` directory in it).

use super::found::Found;
use super::item::Location;
use super::request_key::RequestKey;
use std::path::Path;

/// Host, namespaces (GitLab nests groups) and the project: deeper than this is not gicio's layout.
const MAX_DEPTH: usize = 12;

pub fn scan_home(home: &Path, found: &mut Found) {
    visit(home, home, 0, found);
}

fn visit(root: &Path, dir: &Path, depth: usize, found: &mut Found) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            continue;
        }
        let path = entry.path();
        let Ok(rel) = path.strip_prefix(root) else { continue };
        if entry.file_name().to_string_lossy().contains('@') {
            if let Some((key, what)) = RequestKey::from_home(rel, kind.is_dir()) {
                found.add_home(key, what, path);
            }
        } else if kind.is_dir() {
            if path.join(".git").is_dir() {
                found.clones.push((path, Location::Home));
            } else if depth < MAX_DEPTH {
                visit(root, &path, depth + 1, found);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn finds_copies_progress_and_clones() {
        let home = std::env::temp_dir().join(format!("gicio-test-scan-home-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let group = home.join("gitlab.com/group/sub");
        std::fs::create_dir_all(group.join("proj/.git")).unwrap();
        std::fs::create_dir_all(group.join("proj@mr-12")).unwrap();
        std::fs::write(group.join("proj@mr-12.json"), "{}").unwrap();
        std::fs::write(group.join("proj@mr-12.1700000000.json"), "{}").unwrap();
        std::fs::write(group.join("proj@mr-12.json.tmp"), "{}").unwrap();
        std::fs::write(home.join("github.com-notes.txt"), "").unwrap();
        std::fs::create_dir_all(home.join("github.com/o/r/.git")).unwrap();
        std::fs::create_dir_all(home.join("github.com/o/r/src@x")).unwrap();
        std::fs::write(home.join("github.com/o/r@pr-3.json"), "{}").unwrap();

        let mut found = Found::default();
        scan_home(&home, &mut found);
        let mut clones: Vec<PathBuf> = found.clones.iter().map(|(p, _)| p.clone()).collect();
        clones.sort();
        assert_eq!(clones, vec![group.join("proj"), home.join("github.com/o/r")]);
        assert_eq!(found.requests.len(), 2);
        let mr = &found.requests["gitlab.com/group/sub/proj@mr-12"];
        assert_eq!(mr.copies, vec![(group.join("proj@mr-12"), Location::Home)]);
        assert_eq!(mr.progress, Some(group.join("proj@mr-12.json")));
        assert_eq!(mr.set_aside, vec![group.join("proj@mr-12.1700000000.json")]);
        let pr = &found.requests["github.com/o/r@pr-3"];
        assert!(pr.copies.is_empty() && pr.progress.is_some());
        std::fs::remove_dir_all(&home).unwrap();
    }
}
