use std::fmt;

/// A bookmarked address: always `http://` or `https://`, with no whitespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url(String);

impl Url {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let raw = raw.trim();
        let rest = raw
            .strip_prefix("https://")
            .or_else(|| raw.strip_prefix("http://"))
            .ok_or_else(|| format!("not an http(s) address: {raw}"))?;
        if rest.is_empty() || rest.contains(char::is_whitespace) {
            return Err(format!("invalid address: {raw}"));
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The host part, e.g. `docs.rs` for `https://docs.rs/tokio`.
    pub fn host(&self) -> &str {
        let rest = self.0.split_once("://").map_or(self.0.as_str(), |(_, r)| r);
        rest.split(['/', '?', '#']).next().unwrap_or(rest)
    }
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https() {
        assert!(Url::parse("https://docs.rs").is_ok());
        assert!(Url::parse("  http://example.com/a  ").is_ok());
    }

    #[test]
    fn rejects_other_schemes_and_whitespace() {
        assert!(Url::parse("ftp://example.com").is_err());
        assert!(Url::parse("https://").is_err());
        assert!(Url::parse("https://exa mple.com").is_err());
    }

    #[test]
    fn host() {
        assert_eq!(Url::parse("https://docs.rs/tokio?x=1").unwrap().host(), "docs.rs");
        assert_eq!(Url::parse("http://localhost").unwrap().host(), "localhost");
    }
}
