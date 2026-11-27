use serde::{Deserialize, Serialize};
use std::path::Path;

/// How a review without AI planning is split into steps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FileSplit {
    /// One step per file.
    #[default]
    File,
    /// One step per directory, with the files right in it (subdirectories get steps of their own).
    Directory,
    /// One step per library: a Rust crate, a .NET project, an npm package…
    Library,
}

/// Manifests that make a directory a library, most telling first: a directory with both
/// `Cargo.toml` and `package.json` is a Rust crate with some JavaScript tooling.
const MANIFESTS: &[(&str, &str)] = &[
    ("Cargo.toml", "Rust crate"),
    (".csproj", ".NET project"),
    (".fsproj", ".NET project"),
    (".vbproj", ".NET project"),
    ("go.mod", "Go module"),
    ("pyproject.toml", "Python package"),
    ("setup.py", "Python package"),
    ("pom.xml", "Maven project"),
    ("build.gradle", "Gradle project"),
    ("build.gradle.kts", "Gradle project"),
    ("Package.swift", "Swift package"),
    ("pubspec.yaml", "Dart package"),
    ("mix.exs", "Elixir project"),
    (".gemspec", "Ruby gem"),
    ("composer.json", "PHP package"),
    ("package.json", "npm package"),
];

/// What kind of library the files named `names` make a directory, e.g. "Rust crate" for `Cargo.toml`.
/// A manifest starting with a dot is an extension: `.csproj` matches `App.csproj`.
pub fn library_kind<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<&'static str> {
    let names: Vec<&str> = names.into_iter().collect();
    MANIFESTS.iter().find(|(manifest, _)| names.iter().any(|n| is_manifest(n, manifest))).map(|(_, kind)| *kind)
}

fn is_manifest(name: &str, manifest: &str) -> bool {
    if manifest.starts_with('.') {
        name.len() > manifest.len() && name.ends_with(manifest)
    } else {
        name == manifest
    }
}

/// The kind of library the directory `dir` holds, read from disk; `None` also when it is gone.
pub fn library_kind_on_disk(dir: &Path) -> Option<&'static str> {
    let entries = std::fs::read_dir(dir).ok()?;
    let names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name != "Cargo.toml" || declares_package(&dir.join(name)))
        .collect();
    library_kind(names.iter().map(String::as_str))
}

/// A `Cargo.toml` with only `[workspace]` is no crate: its directory may well be something else.
fn declares_package(cargo_toml: &Path) -> bool {
    std::fs::read_to_string(cargo_toml).is_ok_and(|text| text.lines().any(|l| l.trim() == "[package]"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifests_are_recognised_by_name_or_extension() {
        assert_eq!(library_kind(["src", "Cargo.toml"]), Some("Rust crate"));
        assert_eq!(library_kind(["App.Tests.csproj", "Program.cs"]), Some(".NET project"));
        assert_eq!(library_kind(["README.md", "src"]), None);
        assert_eq!(library_kind([".csproj"]), None);
    }

    #[test]
    fn a_workspace_without_a_package_is_no_crate() {
        let dir = std::env::temp_dir().join(format!("gicio-split-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[workspace]\nmembers = [\"core\"]\n").unwrap();
        std::fs::write(dir.join("package.json"), "{}").unwrap();
        assert_eq!(library_kind_on_disk(&dir), Some("npm package"));
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"app\"\n").unwrap();
        assert_eq!(library_kind_on_disk(&dir), Some("Rust crate"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_most_telling_manifest_wins() {
        assert_eq!(library_kind(["package.json", "Cargo.toml"]), Some("Rust crate"));
    }
}
