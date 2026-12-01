use crate::domain::{FilePath, RepoRoot};
use std::collections::HashSet;
use std::path::Path;

/// Where a file a program named is, for the review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputPlace {
    /// A file of the change.
    InChange(FilePath),
    /// Another file of the repository.
    Outside,
    /// Not a file of the repository (a library, the toolchain, something that only looks like a path).
    Unknown,
}

/// Finds the files a program run in the repository's root names in its output.
pub struct OutputPaths<'a> {
    root: &'a RepoRoot,
    changed: &'a HashSet<FilePath>,
}

impl<'a> OutputPaths<'a> {
    pub fn new(root: &'a RepoRoot, changed: &'a HashSet<FilePath>) -> Self {
        Self { root, changed }
    }

    /// `raw` as printed: absolute, relative to the root, or relative to a package directory
    /// (`go test`), which is matched by its end against the changed files.
    pub fn place(&self, raw: &str) -> OutputPlace {
        let raw = raw.strip_prefix("file://").unwrap_or(raw);
        let absolute = Path::new(raw).is_absolute();
        let file = if absolute { self.root.relative(Path::new(raw)) } else { FilePath::new(&raw.trim_start_matches("./").replace('\\', "/")).ok() };
        let Some(file) = file else { return OutputPlace::Unknown };
        if self.changed.contains(&file) {
            return OutputPlace::InChange(file);
        }
        if self.root.join(&file).is_file() {
            return OutputPlace::Outside;
        }
        if !absolute {
            let tail = format!("/{file}");
            let mut ends = self.changed.iter().filter(|c| c.as_str().ends_with(&tail));
            if let (Some(only), None) = (ends.next(), ends.next()) {
                return OutputPlace::InChange(only.clone());
            }
        }
        OutputPlace::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo(tag: &str) -> RepoRoot {
        let dir = std::env::temp_dir().join(format!("gicio-output-place-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::create_dir_all(dir.join("pkg/sum")).unwrap();
        for f in ["src.rs", "other.rs", "pkg/sum/sum_test.go"] {
            std::fs::write(dir.join(f), "").unwrap();
        }
        RepoRoot::new(dir).unwrap()
    }

    fn paths(list: &[&str]) -> HashSet<FilePath> {
        list.iter().map(|p| FilePath::new(p).unwrap()).collect()
    }

    #[test]
    fn tells_changed_files_from_the_rest() {
        let root = repo("rest");
        let changed = paths(&["src.rs", "pkg/sum/sum_test.go"]);
        let p = OutputPaths::new(&root, &changed);
        let abs: PathBuf = root.path().join("src.rs");
        assert_eq!(p.place(abs.to_str().unwrap()), OutputPlace::InChange(FilePath::new("src.rs").unwrap()));
        assert_eq!(p.place("./src.rs"), OutputPlace::InChange(FilePath::new("src.rs").unwrap()));
        assert_eq!(p.place("other.rs"), OutputPlace::Outside);
        assert_eq!(p.place("sum_test.go"), OutputPlace::InChange(FilePath::new("pkg/sum/sum_test.go").unwrap()));
        assert_eq!(p.place("/rustc/abc/library/core/src/panic.rs"), OutputPlace::Unknown);
        assert_eq!(p.place("example.com"), OutputPlace::Unknown);
        let _ = std::fs::remove_dir_all(root.path());
    }
}
