//! Finds the reviews of repositories' own changes: one file per scope (`review-uncommitted.json`,
//! `review-since-main.json`, and ones moved aside) in `.git/gicio/` of each repository given.

use crate::git;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundReview {
    pub repo: PathBuf,
    pub file: PathBuf,
    /// Moved aside when a review was started fresh: `review-uncommitted.1700000000.json`.
    pub set_aside: bool,
}

/// Each repository once, however it was given (a subdirectory, a link).
pub fn scan_repos(repos: &[PathBuf], skip: impl Fn(&Path) -> bool) -> Vec<FoundReview> {
    let mut seen = Vec::new();
    let mut found = Vec::new();
    for repo in repos {
        let Ok(root) = git::toplevel(repo) else { continue };
        let canonical = std::fs::canonicalize(root.path()).unwrap_or_else(|_| root.path().to_path_buf());
        if seen.contains(&canonical) || skip(root.path()) {
            continue;
        }
        seen.push(canonical);
        let Ok(dir) = git::git_dir(&root) else { continue };
        found.extend(reviews_in(&dir.join("gicio")).into_iter().map(|(file, set_aside)| FoundReview { repo: root.path().to_path_buf(), file, set_aside }));
    }
    found
}

fn reviews_in(dir: &Path) -> Vec<(PathBuf, bool)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut found: Vec<(PathBuf, bool)> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|k| k.is_file()))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let scope = name.strip_prefix("review-")?.strip_suffix(".json")?;
            Some((e.path(), set_aside(scope)))
        })
        .collect();
    found.sort();
    found
}

/// `uncommitted.1700000000`: a Unix time added when moved aside (a ref like `v1.2` has no such
/// long number).
fn set_aside(scope: &str) -> bool {
    scope.rsplit_once('.').is_some_and(|(_, stamp)| stamp.len() >= 9 && stamp.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn finds_review_files_once_per_repository() {
        let repo = std::env::temp_dir().join(format!("gicio-test-scan-repos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(repo.join("src")).unwrap();
        assert!(Command::new("git").current_dir(&repo).args(["init", "-q"]).status().unwrap().success());
        let gicio = repo.join(".git/gicio");
        std::fs::create_dir_all(&gicio).unwrap();
        for name in ["review-uncommitted.json", "review-since-v1.2.json", "review-uncommitted.1700000000.json", "notes.json", "review-x.json.tmp"] {
            std::fs::write(gicio.join(name), "{}").unwrap();
        }
        let found = scan_repos(&[repo.clone(), repo.join("src"), repo.join("missing")], |_| false);
        let names: Vec<(String, bool)> = found.iter().map(|f| (f.file.file_name().unwrap().to_string_lossy().into_owned(), f.set_aside)).collect();
        assert_eq!(names, vec![("review-since-v1.2.json".into(), false), ("review-uncommitted.1700000000.json".into(), true), ("review-uncommitted.json".into(), false)]);
        assert!(scan_repos(&[repo.clone()], |_| true).is_empty());
        std::fs::remove_dir_all(&repo).unwrap();
    }
}
