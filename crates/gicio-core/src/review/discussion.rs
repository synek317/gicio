use crate::ai::AiConversation;
use crate::diff::Side;
use crate::domain::{ChangeId, ChunkId, DiscussionId, FilePath};
use crate::pull_request::comments::{RemoteNoteId, RemoteThread};
use super::FindingLink;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiscussionStatus {
    /// Not resolved yet, so waiting in To do. Reviews saved when a discussion could be left "for later" load as open.
    #[serde(alias = "deferred")]
    Open,
    Resolved,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Anchor {
    pub path: FilePath,
    pub side: Side,
    pub start: u32,
    pub end: u32,
    /// The anchored lines' text when the discussion was created.
    pub excerpt: String,
    /// That code is gone (changed or removed).
    #[serde(default)]
    pub outdated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Author {
    Human,
    Ai { backend: String },
    System,
    /// Someone on the pull or merge request, by their user name there.
    Remote { login: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MessageKind {
    Text,
    Error,
    CodeChanged,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub author: Author,
    pub kind: MessageKind,
    pub body: String,
    pub at: u64,
    /// For a "code changed" note: the AI change it reports, to look at, keep or undo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<ChangeId>,
    /// The comment this message is on the pull or merge request (read from there or posted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<RemoteNoteId>,
}

impl Message {
    pub fn new(author: Author, kind: MessageKind, body: impl Into<String>) -> Self {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        Self { author, kind, body: body.into(), at, change: None, remote: None }
    }

    pub fn with_change(self, change: Option<ChangeId>) -> Self {
        Self { change, ..self }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Discussion {
    pub id: DiscussionId,
    pub chunk: Option<ChunkId>,
    pub anchor: Option<Anchor>,
    pub status: DiscussionStatus,
    pub allow_edits: bool,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub busy: bool,
    /// Which discussion on the pull or merge request this one is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<RemoteThread>,
    /// The AI CLI conversation that answered here, for follow-ups to continue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai: Option<AiConversation>,
    /// The finding (of an AI review, a linter, one of the reviewer's commands) this discussion was
    /// started for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finding: Option<FindingLink>,
}

impl Discussion {
    /// An open comment the AI has not answered: the reviewer's message is the last one (left without
    /// asking the AI). From To do the AI answers all of these at once, like a submitted review.
    pub fn awaits_answer(&self) -> bool {
        self.status == DiscussionStatus::Open && !self.busy && self.messages.iter().rev().find(|m| m.kind == MessageKind::Text).is_some_and(|m| matches!(m.author, Author::Human))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn discussion(messages: Vec<Message>) -> Discussion {
        Discussion { id: DiscussionId::from_raw("t1"), chunk: None, anchor: None, status: DiscussionStatus::Open, allow_edits: true, messages, busy: false, remote: None, ai: None, finding: None }
    }

    fn text(author: Author) -> Message {
        Message::new(author, MessageKind::Text, "x")
    }

    #[test]
    fn a_comment_left_without_the_ai_awaits_an_answer() {
        assert!(discussion(vec![text(Author::Human)]).awaits_answer());
    }

    #[test]
    fn an_answered_comment_does_not() {
        let ai = Author::Ai { backend: "claude".into() };
        assert!(!discussion(vec![text(Author::Human), text(ai)]).awaits_answer());
    }

    #[test]
    fn a_system_note_after_the_comment_does_not_count_as_an_answer() {
        let note = Message::new(Author::System, MessageKind::CodeChanged, "changed");
        assert!(discussion(vec![text(Author::Human), note]).awaits_answer());
    }

    #[test]
    fn resolved_busy_or_empty_discussions_do_not() {
        let mut t = discussion(vec![text(Author::Human)]);
        t.status = DiscussionStatus::Resolved;
        assert!(!t.awaits_answer());
        let mut t = discussion(vec![text(Author::Human)]);
        t.busy = true;
        assert!(!t.awaits_answer());
        assert!(!discussion(vec![]).awaits_answer());
    }

    #[test]
    fn a_discussion_saved_as_left_for_later_loads_as_open() {
        assert_eq!(serde_json::from_str::<DiscussionStatus>("\"deferred\"").unwrap(), DiscussionStatus::Open);
    }
}
