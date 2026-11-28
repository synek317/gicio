use super::{RemoteNoteId, RemoteThread};
use crate::diff::Side;
use crate::domain::FilePath;

/// Where a message goes on the forge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommentTarget {
    /// A reply in a discussion that is already there.
    Reply(RemoteThread),
    /// A new discussion on lines of code.
    Inline(InlinePosition),
    /// A new comment on the request as a whole.
    General,
}

/// Lines of the request's diff, numbered in its latest commit (new side) or in the commit it
/// branched off (old side).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlinePosition {
    pub path: FilePath,
    /// The file's name on the old side, when it was renamed.
    pub old_path: Option<FilePath>,
    pub side: Side,
    pub start: u32,
    pub end: u32,
    /// The same line as `end` on the other side, when it is unchanged (GitLab wants both).
    pub paired: Option<u32>,
}

/// What the forge made of a posted message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posted {
    pub note: RemoteNoteId,
    /// The discussion it went to (new for a new one).
    pub thread: RemoteThread,
}
