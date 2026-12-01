use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// What a project command runs: one line for the system shell (`sh -c`, `cmd /C`), in the
/// repository's root. Not blank.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ShellLine(String);

impl ShellLine {
    pub fn new(raw: &str) -> Result<Self> {
        let line = raw.trim();
        if line.is_empty() {
            bail!("a command needs something to run");
        }
        Ok(Self(line.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ShellLine {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::new(&s)
    }
}

impl From<ShellLine> for String {
    fn from(l: ShellLine) -> String {
        l.0
    }
}

impl fmt::Display for ShellLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_rejects_blank_lines() {
        assert_eq!(ShellLine::new(" cargo test\n").unwrap().as_str(), "cargo test");
        assert!(ShellLine::new("").is_err());
    }
}
