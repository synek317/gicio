use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The forge's id of one comment (GitHub and GitLab both number them).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RemoteNoteId(u64);

impl RemoteNoteId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for RemoteNoteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// GitLab's id of a discussion: a hex string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct GitLabDiscussionId(String);

impl GitLabDiscussionId {
    pub fn new(raw: &str) -> Result<Self> {
        if raw.is_empty() || !raw.chars().all(|c| c.is_ascii_hexdigit()) {
            bail!("invalid GitLab discussion id: {raw:?}");
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for GitLabDiscussionId {
    type Error = anyhow::Error;
    fn try_from(s: String) -> Result<Self> {
        Self::new(&s)
    }
}

impl From<GitLabDiscussionId> for String {
    fn from(d: GitLabDiscussionId) -> String {
        d.0
    }
}

/// Which discussion on the forge a review thread is.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RemoteThread {
    /// Comments on code in a GitHub pull request, answered through the first of them.
    GitHubReview { root: RemoteNoteId },
    /// The comments of a GitHub pull request that are not on code (its Conversation tab).
    GitHubConversation,
    GitLabDiscussion { id: GitLabDiscussionId },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discussion_ids_are_hex() {
        assert!(GitLabDiscussionId::new("6a9c1750b37d513a43987b574953fceb50b03ce7").is_ok());
        assert!(GitLabDiscussionId::new("").is_err());
        assert!(GitLabDiscussionId::new("../x").is_err());
    }

    #[test]
    fn threads_serialize_with_a_kind() {
        let t = RemoteThread::GitHubReview { root: RemoteNoteId::new(5) };
        assert_eq!(serde_json::to_string(&t).unwrap(), r#"{"kind":"gitHubReview","root":5}"#);
    }
}
