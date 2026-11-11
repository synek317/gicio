use std::fmt;

/// A bookmark's title: one line, no tabs, never empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    pub fn new(raw: &str) -> Result<Self, String> {
        let title = raw.trim();
        if title.is_empty() {
            return Err("empty title".to_string());
        }
        if title.contains(['\t', '\n', '\r']) {
            return Err(format!("a title cannot contain tabs or line breaks: {title:?}"));
        }
        Ok(Self(title.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Title {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims() {
        assert_eq!(Title::new("  Tokio docs ").unwrap().to_string(), "Tokio docs");
    }

    #[test]
    fn rejects_empty_and_multiline() {
        assert!(Title::new("   ").is_err());
        assert!(Title::new("a\tb").is_err());
        assert!(Title::new("a\nb").is_err());
    }
}
