use super::{Chunk, Discussion, Marks, Message};
use crate::ai::AiBackend;
use crate::domain::{ChunkId, CommitId, DiscussionId, GitRef, RepoRoot, Timestamp};
use serde::{Deserialize, Serialize};

/// Everything about a review that is persisted between runs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewState {
    pub repo: RepoRoot,
    pub base_ref: GitRef,
    pub base_commit: CommitId,
    #[serde(deserialize_with = "crate::ai::lenient_backend")]
    pub backend: AiBackend,
    pub chunks: Vec<Chunk>,
    pub marks: Marks,
    /// Saved as `threads` before they were called discussions.
    #[serde(alias = "threads")]
    pub discussions: Vec<Discussion>,
    pub planned_by_ai: bool,
    /// How many steps the AI was last asked to plan.
    #[serde(default)]
    pub step_count: crate::ai::StepCount,
    /// How the steps are split when the AI does not plan them.
    #[serde(default)]
    pub file_split: super::FileSplit,
    #[serde(default)]
    pub diff_options: crate::diff::DiffOptions,
    #[serde(default)]
    pub stage_mode: crate::stage::StageMode,
    /// Free conversation about the whole change (the Chat tab).
    #[serde(default)]
    pub chat: Vec<Message>,
    /// The AI CLI conversation that answered in the Chat tab, for follow-ups to continue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_ai: Option<crate::ai::AiConversation>,
    #[serde(default)]
    pub summary: Option<Message>,
    #[serde(default)]
    pub findings: Vec<super::Finding>,
    /// What AI jobs changed, to keep or undo.
    #[serde(default)]
    pub changes: Vec<super::AgentChange>,
    /// Fingerprint of the change at the last save, to recognise it next time.
    #[serde(default)]
    pub line_signature: Vec<u64>,
    /// The step the reviewer was on.
    #[serde(default)]
    pub last_chunk: Option<ChunkId>,
    /// What the change was supposed to do.
    #[serde(default)]
    pub intent: Option<super::Intent>,
    /// The last check of the change against `intent`.
    #[serde(default)]
    pub intent_check: Option<super::IntentCheck>,
    /// Comments of the pull or merge request whose discussions the reviewer deleted here: syncing the
    /// comments again does not bring them back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forgotten_remote_notes: Vec<crate::pull_request::comments::RemoteNoteId>,
    /// The pull or merge request under review, when the review was opened from its URL.
    #[serde(default)]
    pub pull_request: Option<crate::pull_request::PullRequestInfo>,
    /// What the AI reviewer concluded the last time it reviewed (part of) the change.
    #[serde(default)]
    pub ai_conclusions: Option<super::AiConclusions>,
    /// When the review was started. Missing in reviews kept before it was recorded (then the file's
    /// own time is taken once). When it was last saved is written next to it (see `store::save`).
    #[serde(default)]
    pub created_at: Option<Timestamp>,
    next_id: u64,
}

impl ReviewState {
    pub fn new(repo: RepoRoot, base_ref: GitRef, base_commit: CommitId, backend: AiBackend) -> Self {
        Self { repo, base_ref, base_commit, backend, chunks: Vec::new(), marks: Marks::default(), discussions: Vec::new(), planned_by_ai: false, step_count: Default::default(), file_split: Default::default(), diff_options: Default::default(), stage_mode: Default::default(), chat: Vec::new(), chat_ai: None, summary: None, findings: Vec::new(), changes: Vec::new(), line_signature: Vec::new(), last_chunk: None, intent: None, intent_check: None, forgotten_remote_notes: Vec::new(), pull_request: None, ai_conclusions: None, created_at: Some(Timestamp::now()), next_id: 1 }
    }

    fn next(&mut self) -> u64 {
        let n = self.next_id;
        self.next_id += 1;
        n
    }

    pub fn next_chunk_id(&mut self) -> ChunkId {
        ChunkId::new(self.next())
    }

    pub fn next_discussion_id(&mut self) -> DiscussionId {
        DiscussionId::new(self.next())
    }

    pub fn next_change_id(&mut self) -> crate::domain::ChangeId {
        crate::domain::ChangeId::new(self.next())
    }

    pub fn next_finding_id(&mut self) -> super::FindingId {
        super::FindingId::new(self.next())
    }

    pub fn next_requirement_id(&mut self) -> super::RequirementId {
        super::RequirementId::new(self.next())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{AgentChange, DiscussionStatus};

    /// A new review of a fresh repository named `name`, as saved.
    fn saved(name: &str) -> serde_json::Value {
        let dir = std::env::temp_dir().join(format!("gicio-test-state-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(&dir).status().unwrap().success());
        let repo = RepoRoot::new(dir.canonicalize().unwrap()).unwrap();
        let commit = CommitId::new("0123456789abcdef0123456789abcdef01234567").unwrap();
        serde_json::to_value(ReviewState::new(repo, GitRef::new("HEAD").unwrap(), commit, AiBackend::default())).unwrap()
    }

    #[test]
    fn a_review_saved_with_threads_loads_them_as_discussions() {
        let mut v = saved("threads");
        let o = v.as_object_mut().unwrap();
        o.remove("discussions");
        o.insert("threads".into(), serde_json::json!([{ "id": "t1", "chunk": null, "anchor": null, "status": "open", "allowEdits": true, "messages": [] }]));
        o.insert("changes".into(), serde_json::json!([{ "id": "a2", "title": "Fix", "by": "claude", "thread": "t1", "before": "b".repeat(40), "after": "c".repeat(40), "files": [], "status": "pending" }]));
        let s: ReviewState = serde_json::from_value(v).unwrap();
        assert_eq!((s.discussions.len(), s.discussions[0].status), (1, DiscussionStatus::Open));
        let c: &AgentChange = &s.changes[0];
        assert_eq!(c.discussion.as_ref().map(|d| d.as_str()), Some("t1"));
    }

    #[test]
    fn discussions_are_saved_under_their_own_name() {
        let v = saved("discussions");
        assert!(v.get("discussions").is_some() && v.get("threads").is_none());
    }
}
