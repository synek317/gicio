use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

/// The title of a new pull or merge request: one non-empty line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RequestTitle(String);

impl RequestTitle {
    pub fn new(raw: &str) -> Result<Self> {
        let title = raw.trim();
        if title.is_empty() || title.contains(['\n', '\r']) {
            bail!("a title is one line of text");
        }
        Ok(Self(title.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RequestTitle {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::new(&s)
    }
}

impl From<RequestTitle> for String {
    fn from(t: RequestTitle) -> String {
        t.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_only() {
        assert_eq!(RequestTitle::new(" Fix it ").unwrap().as_str(), "Fix it");
        assert!(RequestTitle::new("").is_err());
        assert!(RequestTitle::new("a\nb").is_err());
    }
}
