use crate::domain::{FilePath, RepoRoot};
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};

/// Files that mark the root of a part a project builds or packages on its own.
const MANIFESTS: &[&str] = &[
    "Cargo.toml", "package.json", "deno.json", "go.mod", "pyproject.toml", "setup.py", "pom.xml", "build.gradle", "build.gradle.kts",
    "build.sbt", "composer.json", "mix.exs", "pubspec.yaml", "Package.swift", "project.clj", "dune-project",
];
const MANIFEST_EXTENSIONS: &[&str] = &["csproj", "fsproj", "vbproj", "gemspec", "cabal"];

/// A module of the project, named by the directory of its manifest.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Module {
    RepoRoot,
    Dir(FilePath),
}

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Module::RepoRoot => f.write_str("the repository root"),
            Module::Dir(dir) => write!(f, "{dir}/"),
        }
    }
}

/// The modules the files belong to: for each file, the nearest directory above it that holds a
/// manifest. Files outside every module are left out.
pub fn touched_modules<'a>(repo: &RepoRoot, files: impl IntoIterator<Item = &'a FilePath>) -> Vec<Module> {
    let mut has_manifest: HashMap<PathBuf, bool> = HashMap::new();
    let dirs: BTreeSet<PathBuf> = files.into_iter().filter_map(|f| Path::new(f.as_str()).parent().map(Path::to_path_buf)).collect();
    let modules: BTreeSet<Module> = dirs
        .iter()
        .filter_map(|dir| {
            dir.ancestors()
                .find(|d| *has_manifest.entry(d.to_path_buf()).or_insert_with(|| holds_manifest(&repo.path().join(d))))
                .map(module_of)
        })
        .collect();
    modules.into_iter().collect()
}

fn holds_manifest(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    entries.flatten().any(|e| {
        let name = e.file_name();
        let path = Path::new(&name);
        MANIFESTS.iter().any(|m| path == Path::new(m)) || path.extension().and_then(|x| x.to_str()).is_some_and(|x| MANIFEST_EXTENSIONS.contains(&x))
    })
}

fn module_of(dir: &Path) -> Module {
    let parts: Option<Vec<&str>> = dir.components().map(|c| c.as_os_str().to_str()).collect();
    match parts.and_then(|p| FilePath::new(&p.join("/")).ok()) {
        Some(dir) => Module::Dir(dir),
        None => Module::RepoRoot,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo(name: &str, files: &[&str]) -> RepoRoot {
        let root = std::env::temp_dir().join(format!("gicio-test-modules-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join(".git")).unwrap();
        for file in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        RepoRoot::new(root).unwrap()
    }

    fn touched(repo: &RepoRoot, files: &[&str]) -> Vec<String> {
        let files: Vec<FilePath> = files.iter().map(|f| FilePath::new(f).unwrap()).collect();
        touched_modules(repo, &files).iter().map(ToString::to_string).collect()
    }

    #[test]
    fn each_file_belongs_to_the_nearest_manifest_above_it() {
        let repo = repo("nearest", &["package.json", "libs/core/core.csproj", "libs/core/src/a.cs", "apps/web/package.json"]);
        let files = ["libs/core/src/a.cs", "libs/core/src/deep/b.cs", "apps/web/src/x.ts", "src/main.ts", "README.md", "apps/web/src/y.ts"];
        assert_eq!(touched(&repo, &files), ["the repository root", "apps/web/", "libs/core/"]);
    }

    #[test]
    fn files_outside_every_module_are_left_out() {
        let repo = repo("outside", &["tools/go.mod"]);
        assert_eq!(touched(&repo, &["docs/a.md", "tools/main.go"]), ["tools/"]);
    }
}
