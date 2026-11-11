use std::fmt;

/// A tag: lowercase letters, digits, `-` and `_`, never empty.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag(String);

impl Tag {
    /// Lowercases `raw`; rejects anything with spaces, commas or other punctuation.
    pub fn new(raw: &str) -> Result<Self, String> {
        let tag = raw.trim().to_lowercase();
        if tag.is_empty() {
            return Err("empty tag".to_string());
        }
        if !tag.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err(format!("a tag can contain only letters, digits, - and _: {raw:?}"));
        }
        Ok(Self(tag))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowercases() {
        assert_eq!(Tag::new(" Rust ").unwrap().as_str(), "rust");
        assert_eq!(Tag::new("async_io").unwrap().as_str(), "async_io");
    }

    #[test]
    fn rejects_spaces_and_separators() {
        assert!(Tag::new("").is_err());
        assert!(Tag::new("web dev").is_err());
        assert!(Tag::new("a,b").is_err());
    }
}
