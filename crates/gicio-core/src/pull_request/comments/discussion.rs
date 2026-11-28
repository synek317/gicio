use super::{RemoteNoteId, RemoteThread};
use crate::diff::Side;
use crate::domain::FilePath;

/// One discussion as the forge has it.
#[derive(Debug, Clone)]
pub struct RemoteDiscussion {
    pub thread: RemoteThread,
    /// The lines it is about; `None` for comments on the request as a whole.
    pub anchor: Option<RemoteAnchor>,
    pub resolved: bool,
    pub notes: Vec<RemoteNote>,
}

/// Lines a discussion is on: in the request's latest commit (new side) or where it branched off
/// (old side).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteAnchor {
    pub path: FilePath,
    pub side: Side,
    pub start: u32,
    pub end: u32,
    /// The commented code has changed since (the forge shows it as outdated).
    pub outdated: bool,
}

#[derive(Debug, Clone)]
pub struct RemoteNote {
    pub id: RemoteNoteId,
    /// The author's user name on the forge.
    pub author: String,
    pub body: String,
    /// Unix seconds.
    pub at: u64,
}
