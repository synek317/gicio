use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

/// What the reviewer writes with their verdict: never empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct VerdictNote(String);

impl VerdictNote {
    pub fn new(raw: &str) -> Result<Self> {
        let text = raw.trim();
        if text.is_empty() {
            bail!("the comment is empty");
        }
        Ok(Self(text.to_string()))
    }

    /// `None` for a blank text: the comment is optional for some verdicts.
    pub fn optional(raw: Option<&str>) -> Option<Self> {
        raw.and_then(|r| Self::new(r).ok())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for VerdictNote {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::new(&s)
    }
}

impl From<VerdictNote> for String {
    fn from(n: VerdictNote) -> String {
        n.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_is_no_note() {
        assert_eq!(VerdictNote::new("  ok \n").unwrap().as_str(), "ok");
        assert!(VerdictNote::new(" \n").is_err());
        assert!(VerdictNote::optional(Some("  ")).is_none());
        assert!(VerdictNote::optional(None).is_none());
    }
}
