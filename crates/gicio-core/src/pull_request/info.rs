use super::PullRequestUrl;
use serde::{Deserialize, Serialize};

/// The request a review is about, remembered with the review and shown in its top bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestInfo {
    pub url: PullRequestUrl,
    /// Known only when the forge's CLI (`gh`, `glab`) is installed.
    #[serde(default)]
    pub title: Option<String>,
}
