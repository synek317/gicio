use crate::ai::AiConversation;
use crate::diff::Side;
use crate::domain::{ChangeId, ChunkId, FilePath, ThreadId};
use crate::pull_request::comments::{RemoteNoteId, RemoteThread};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThreadStatus {
    /// Not resolved yet, so waiting in To do. Reviews saved when a thread could be left "for later" load as open.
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
    /// The anchored lines' text when the thread was created.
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
pub struct Thread {
    pub id: ThreadId,
    pub chunk: Option<ChunkId>,
    pub anchor: Option<Anchor>,
    pub status: ThreadStatus,
    pub allow_edits: bool,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub busy: bool,
    /// The discussion this thread is on the pull or merge request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<RemoteThread>,
    /// The AI CLI conversation that answered here, for follow-ups to continue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai: Option<AiConversation>,
}

impl Thread {
    /// An open comment the AI has not answered: the reviewer's message is the last one (left without
    /// asking the AI). From To do the AI answers all of these at once, like a submitted review.
    pub fn awaits_answer(&self) -> bool {
        self.status == ThreadStatus::Open && !self.busy && self.messages.iter().rev().find(|m| m.kind == MessageKind::Text).is_some_and(|m| matches!(m.author, Author::Human))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thread(messages: Vec<Message>) -> Thread {
        Thread { id: ThreadId::from_raw("t1"), chunk: None, anchor: None, status: ThreadStatus::Open, allow_edits: true, messages, busy: false, remote: None, ai: None }
    }

    fn text(author: Author) -> Message {
        Message::new(author, MessageKind::Text, "x")
    }

    #[test]
    fn a_comment_left_without_the_ai_awaits_an_answer() {
        assert!(thread(vec![text(Author::Human)]).awaits_answer());
    }

    #[test]
    fn an_answered_comment_does_not() {
        let ai = Author::Ai { backend: "claude".into() };
        assert!(!thread(vec![text(Author::Human), text(ai)]).awaits_answer());
    }

    #[test]
    fn a_system_note_after_the_comment_does_not_count_as_an_answer() {
        let note = Message::new(Author::System, MessageKind::CodeChanged, "changed");
        assert!(thread(vec![text(Author::Human), note]).awaits_answer());
    }

    #[test]
    fn resolved_busy_or_empty_threads_do_not() {
        let mut t = thread(vec![text(Author::Human)]);
        t.status = ThreadStatus::Resolved;
        assert!(!t.awaits_answer());
        let mut t = thread(vec![text(Author::Human)]);
        t.busy = true;
        assert!(!t.awaits_answer());
        assert!(!thread(vec![]).awaits_answer());
    }

    #[test]
    fn a_thread_saved_as_left_for_later_loads_as_open() {
        assert_eq!(serde_json::from_str::<ThreadStatus>("\"deferred\"").unwrap(), ThreadStatus::Open);
    }
}
