use serde::{Deserialize, Serialize};

/// The AI reviewer's overall verdict on the last part of the change it reviewed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConclusions {
    /// What was reviewed, such as "AI review of the whole change".
    pub title: String,
    /// Markdown.
    pub text: String,
    /// How many findings that review reported.
    pub findings: usize,
}
