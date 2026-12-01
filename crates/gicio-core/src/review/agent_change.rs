use crate::domain::{ChangeId, DiscussionId, FilePath, TreeId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChangeStatus {
    /// Waiting for the reviewer to keep or undo it.
    Pending,
    /// Kept; the lines it wrote count as reviewed.
    Accepted,
    /// Undone; its files were put back as they were before.
    Rejected,
    /// Left as it is: out of To do, the code stays, its lines are reviewed like any other.
    Dismissed,
}

/// What one AI job (or tool) changed in the working tree: snapshots of the whole tree before and after.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentChange {
    pub id: ChangeId,
    pub title: String,
    /// Who made it: the AI backend or the tool.
    pub by: String,
    /// The discussion it answered, if any (saved as `thread` before they were called discussions).
    #[serde(alias = "thread")]
    pub discussion: Option<DiscussionId>,
    pub before: TreeId,
    pub after: TreeId,
    pub files: Vec<FilePath>,
    pub status: ChangeStatus,
}
