use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// A branch name git accepts (`git check-ref-format --branch`), safe to pass as an argument.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BranchName(String);

impl BranchName {
    pub fn new(raw: &str) -> Result<Self> {
        let name = raw.trim();
        let bad_char = name.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '~' | '^' | ':' | '?' | '*' | '[' | '\\'));
        let bad_part = name.split('/').any(|p| p.is_empty() || p.starts_with('.') || p.ends_with(".lock"));
        if name.is_empty() || name == "@" || name.starts_with('-') || name.ends_with('.') || name.contains("..") || name.contains("@{") || bad_char || bad_part {
            bail!("not a valid branch name: {raw:?}");
        }
        Ok(Self(name.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The full ref on a remote: `refs/heads/<name>`.
    pub fn remote_ref(&self) -> String {
        format!("refs/heads/{}", self.0)
    }
}

impl fmt::Display for BranchName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for BranchName {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::new(&s)
    }
}

impl From<BranchName> for String {
    fn from(b: BranchName) -> String {
        b.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_usual_branch_names() {
        for good in ["main", "feature/login-form", "review/pr-12", "fix_1.2"] {
            assert_eq!(BranchName::new(good).unwrap().as_str(), good);
        }
        assert_eq!(BranchName::new("x").unwrap().remote_ref(), "refs/heads/x");
    }

    #[test]
    fn rejects_what_git_rejects() {
        for bad in ["", "-x", "a b", "a..b", "a/", "/a", "a//b", ".a", "a/.b", "a.lock", "a.", "a@{1}", "@", "a:b", "a~1", "a^", "a?", "a*", "a[", "a\\b"] {
            assert!(BranchName::new(bad).is_err(), "{bad}");
        }
    }
}
