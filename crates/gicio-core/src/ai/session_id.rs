use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

const MAX_LEN: usize = 128;

/// The id of a conversation an AI CLI keeps on disk, to continue it in a later call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AiSessionId(String);

impl AiSessionId {
    /// Only letters, digits, `-` and `_`, so it is safe as a command-line argument.
    pub fn new(raw: &str) -> Result<Self> {
        let raw = raw.trim();
        if raw.is_empty() || raw.len() > MAX_LEN || raw.starts_with('-') || !raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
            bail!("invalid AI session id: {raw:?}");
        }
        Ok(Self(raw.to_string()))
    }

    /// A new random id (a UUID, which every CLI that lets us choose the id accepts).
    pub fn generate() -> Self {
        Self(uuid::Uuid::new_v4().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for AiSessionId {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::new(&s)
    }
}

impl From<AiSessionId> for String {
    fn from(id: AiSessionId) -> String {
        id.0
    }
}

impl fmt::Display for AiSessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_uuids() {
        assert_eq!(AiSessionId::new(" 01a23029-5445-70d0-8ab2-15e37f3ad80f ").unwrap().as_str(), "01a23029-5445-70d0-8ab2-15e37f3ad80f");
    }

    #[test]
    fn rejects_what_could_be_read_as_more_than_an_id() {
        for bad in ["", "-x", "a b", "a;b", "a/b", &"a".repeat(MAX_LEN + 1)] {
            assert!(AiSessionId::new(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn generated_ids_are_valid_and_differ() {
        let (a, b) = (AiSessionId::generate(), AiSessionId::generate());
        assert_ne!(a, b);
        assert!(AiSessionId::new(a.as_str()).is_ok());
    }
}
