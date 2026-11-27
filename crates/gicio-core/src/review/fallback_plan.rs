use super::{FileSplit, PlannedChunk, PlannedItem};
use crate::diff::FileDiff;
use std::collections::HashMap;

fn is_test_path(path: &str) -> bool {
    path.contains("/tests/") || path.starts_with("tests/") || path.contains("_test.") || path.contains("test_")
}

fn is_test(f: &FileDiff) -> bool {
    is_test_path(f.path.as_str())
}

/// The directory of a repo-relative path; `""` is the repository root.
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// Where a step of a split by directory or library lives. `kind`: what the directory is, e.g. "Rust crate".
#[derive(Debug, Clone, PartialEq, Eq)]
struct Place {
    dir: String,
    kind: &'static str,
}

/// The closest directory above `file` that `kind_of_dir` calls a library; the repository root otherwise.
fn library_of(file: &str, kind_of_dir: &mut impl FnMut(&str) -> Option<&'static str>) -> Place {
    let mut dir = parent(file);
    loop {
        if let Some(kind) = kind_of_dir(dir) {
            return Place { dir: dir.to_string(), kind };
        }
        if dir.is_empty() {
            return Place { dir: String::new(), kind: "Files outside any library" };
        }
        dir = parent(dir);
    }
}

fn file_step(f: &FileDiff) -> PlannedChunk {
    PlannedChunk {
        title: f.path.to_string(),
        summary: format!("{:?} file, {} hunk(s).", f.status, f.hunks.len()),
        items: f.hunks.iter().map(|h| PlannedItem { hunk: h.id.clone(), part: None }).collect(),
        notes: Vec::new(),
        group: None,
    }
}

fn place_step(place: &Place, files: &[&FileDiff]) -> PlannedChunk {
    let title = if place.dir.is_empty() { "Repository root".to_string() } else { place.dir.clone() };
    let hunks: usize = files.iter().map(|f| f.hunks.len()).sum();
    let list: Vec<String> = files.iter().map(|f| format!("- `{}`", f.path)).collect();
    PlannedChunk {
        title,
        summary: format!("{}: {} file(s), {hunks} hunk(s).\n\n{}", place.kind, files.len(), list.join("\n")),
        items: files.iter().flat_map(|f| f.hunks.iter()).map(|h| PlannedItem { hunk: h.id.clone(), part: None }).collect(),
        notes: Vec::new(),
        group: None,
    }
}

/// Files grouped by where they live, sources before tests in each group; groups of tests only come last.
fn group_by_place(files: Vec<&FileDiff>, mut place_of: impl FnMut(&str) -> Place) -> Vec<(Place, Vec<&FileDiff>)> {
    let mut groups: Vec<(Place, Vec<&FileDiff>)> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for f in files {
        let place = place_of(f.path.as_str());
        let i = *index.entry(place.dir.clone()).or_insert_with(|| {
            groups.push((place, Vec::new()));
            groups.len() - 1
        });
        groups[i].1.push(f);
    }
    groups.sort_by_key(|(place, fs)| (fs.iter().all(|f| is_test(f)), place.dir.clone()));
    groups
}

/// Steps without AI: one per file, directory or library (`kind_of_dir` tells which directories are
/// libraries), sources before tests. Used before (or instead of) AI planning.
pub fn fallback_plan(files: &[FileDiff], split: FileSplit, mut kind_of_dir: impl FnMut(&str) -> Option<&'static str>) -> Vec<PlannedChunk> {
    let mut files: Vec<&FileDiff> = files.iter().filter(|f| !f.hunks.is_empty()).collect();
    files.sort_by_key(|f| (is_test(f), f.path.as_str().to_string()));
    let groups = match split {
        FileSplit::File => return files.into_iter().map(file_step).collect(),
        FileSplit::Directory => group_by_place(files, |path| Place { dir: parent(path).to_string(), kind: "Directory" }),
        FileSplit::Library => group_by_place(files, |path| library_of(path, &mut kind_of_dir)),
    };
    groups.iter().map(|(place, fs)| place_step(place, fs)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::{DiffLine, FileStatus, Hunk, LineKind};
    use crate::domain::{FilePath, HunkId};

    fn file(path: &str) -> FileDiff {
        let line = DiffLine { kind: LineKind::Added, old_no: None, new_no: Some(1), text: "x".into() };
        let hunk = Hunk { id: HunkId::from_content(path, "x", 0), path: FilePath::new(path).unwrap(), old_start: 0, old_len: 0, new_start: 1, new_len: 1, lines: vec![line] };
        FileDiff { path: FilePath::new(path).unwrap(), old_path: None, status: FileStatus::Added, binary: false, hunks: vec![hunk] }
    }

    fn titles(steps: &[PlannedChunk]) -> Vec<&str> {
        steps.iter().map(|s| s.title.as_str()).collect()
    }

    /// A repository with a Rust crate in `core` and a .NET project in `app`.
    fn kind_of_dir(dir: &str) -> Option<&'static str> {
        match dir {
            "core" => Some("Rust crate"),
            "app" => Some(".NET project"),
            _ => None,
        }
    }

    fn sample() -> Vec<FileDiff> {
        ["core/src/lib.rs", "core/tests/it.rs", "core/src/a/b.rs", "app/Program.cs", "README.md", "tests/e2e.rs"].map(file).to_vec()
    }

    #[test]
    fn split_by_file_puts_sources_before_tests() {
        let steps = fallback_plan(&sample(), FileSplit::File, kind_of_dir);
        assert_eq!(titles(&steps), ["README.md", "app/Program.cs", "core/src/a/b.rs", "core/src/lib.rs", "core/tests/it.rs", "tests/e2e.rs"]);
    }

    #[test]
    fn split_by_directory_keeps_subdirectories_apart() {
        let steps = fallback_plan(&sample(), FileSplit::Directory, kind_of_dir);
        assert_eq!(titles(&steps), ["Repository root", "app", "core/src", "core/src/a", "core/tests", "tests"]);
    }

    #[test]
    fn split_by_library_takes_the_closest_manifest_and_leaves_the_rest_at_the_root() {
        let steps = fallback_plan(&sample(), FileSplit::Library, kind_of_dir);
        assert_eq!(titles(&steps), ["Repository root", "app", "core"]);
        assert_eq!(steps[2].items.len(), 3);
        assert!(steps[2].summary.starts_with("Rust crate: 3 file(s)"));
        assert!(steps[0].summary.contains("`tests/e2e.rs`"));
    }

    #[test]
    fn a_library_at_the_root_takes_its_kind() {
        let steps = fallback_plan(&[file("src/main.rs")], FileSplit::Library, |dir: &str| dir.is_empty().then_some("Rust crate"));
        assert_eq!(titles(&steps), ["Repository root"]);
        assert!(steps[0].summary.starts_with("Rust crate"));
    }
}
