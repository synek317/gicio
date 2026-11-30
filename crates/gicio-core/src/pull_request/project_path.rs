use anyhow::{bail, Result};
use std::fmt;
use std::path::PathBuf;

/// A project on a forge: `owner/repo` on GitHub, `group/subgroup/project` on GitLab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPath(String);

impl ProjectPath {
    /// From path segments, the last one maybe ending in `.git`.
    pub fn new(raw: &str) -> Result<Self> {
        let raw = raw.trim().trim_matches('/');
        let raw = raw.strip_suffix(".git").unwrap_or(raw);
        let segments: Vec<&str> = raw.split('/').collect();
        let valid = |s: &str| !s.is_empty() && s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if segments.len() < 2 || !segments.iter().all(|s| valid(s)) {
            bail!("not a project path (owner/name): {raw:?}");
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The project's own name, the last segment.
    pub fn name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }

    /// Forges treat project paths case-insensitively.
    pub fn same_as(&self, other: &ProjectPath) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }

    /// Nested directories, one per segment, as written in the URL.
    pub fn dir(&self) -> PathBuf {
        self.0.split('/').collect()
    }

    /// Like `dir`, but the same for every way of writing the path (forges ignore case).
    pub fn key_dir(&self) -> PathBuf {
        self.0.to_ascii_lowercase().split('/').collect()
    }
}

impl fmt::Display for ProjectPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_owner_and_nested_groups() {
        assert_eq!(ProjectPath::new("/a/b.git").unwrap().as_str(), "a/b");
        let p = ProjectPath::new("group/sub/my.project").unwrap();
        assert_eq!(p.name(), "my.project");
        assert_eq!(p.dir(), PathBuf::from("group").join("sub").join("my.project"));
        assert_eq!(ProjectPath::new("Group/My.Project").unwrap().key_dir(), PathBuf::from("group").join("my.project"));
        assert!(p.same_as(&ProjectPath::new("Group/Sub/My.Project").unwrap()));
    }

    #[test]
    fn rejects_single_segments_and_escapes() {
        for bad in ["repo", "a//b", "a/../b", "a/b c", ""] {
            assert!(ProjectPath::new(bad).is_err(), "{bad}");
        }
    }
}
