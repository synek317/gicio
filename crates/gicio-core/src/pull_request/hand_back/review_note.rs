use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

/// A comment of the reviewer's to the request: never empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ReviewNote(String);

impl ReviewNote {
    pub fn new(raw: &str) -> Result<Self> {
        let text = raw.trim();
        if text.is_empty() {
            bail!("the comment is empty");
        }
        Ok(Self(text.to_string()))
    }

    /// `None` for a blank text: the comment is optional.
    pub fn optional(raw: Option<&str>) -> Option<Self> {
        raw.and_then(|r| Self::new(r).ok())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ReviewNote {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::new(&s)
    }
}

impl From<ReviewNote> for String {
    fn from(n: ReviewNote) -> String {
        n.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_is_no_note() {
        assert_eq!(ReviewNote::new("  ok \n").unwrap().as_str(), "ok");
        assert!(ReviewNote::new(" \n").is_err());
        assert!(ReviewNote::optional(Some("  ")).is_none());
        assert!(ReviewNote::optional(None).is_none());
    }
}
