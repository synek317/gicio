//! Deleting a discussion: for one that leads nowhere (an old comment about code long gone), when
//! resolving it would keep it around for nothing.

use super::{ChunkOrigin, FindingStatus, Session};
use crate::domain::DiscussionId;
use anyhow::Result;

impl Session {
    /// Deletes a discussion and forgets every link to it. The finding it was started for is
    /// dismissed (else the next sync would start it again); comments read from the pull or merge
    /// request are remembered, so syncing them again does not bring it back.
    pub fn delete_discussion(&mut self, id: &DiscussionId) -> Result<()> {
        self.ensure_not_busy(id)?;
        let pos = self.state.discussions.iter().position(|d| &d.id == id).expect("ensure_not_busy found it");
        let d = self.state.discussions.remove(pos);
        if let Some(link) = &d.finding {
            for f in self.state.findings.iter_mut().filter(|f| f.id == link.id && f.status == FindingStatus::Open) {
                f.status = FindingStatus::Dismissed;
            }
        }
        self.state.forgotten_remote_notes.extend(d.messages.iter().filter_map(|m| m.remote));
        for c in self.state.changes.iter_mut().filter(|c| c.discussion.as_ref() == Some(id)) {
            c.discussion = None;
        }
        for c in self.state.chunks.iter_mut() {
            if let ChunkOrigin::FollowUp { discussion } = &mut c.origin
                && discussion.as_ref() == Some(id)
            {
                *discussion = None;
            }
        }
        self.touch();
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::AiBackend;
    use crate::domain::{FilePath, GitRef};
    use crate::pull_request::comments::{RemoteDiscussion, RemoteNote, RemoteNoteId, RemoteThread};
    use crate::review::FindingSource;
    use crate::stage::StageMode;
    use crate::tools::{CommandName, ToolDiagnostic};
    use std::path::PathBuf;
    use std::process::Command;

    fn repo(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gicio-test-discussion-delete-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| assert!(Command::new("git").current_dir(&dir).args(args).output().unwrap().status.success());
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@t"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\nfn unused() {}\n").unwrap();
        dir
    }

    fn open(dir: &std::path::Path) -> Session {
        Session::open(dir, GitRef::new("HEAD").unwrap(), AiBackend::default(), StageMode::Memory).unwrap()
    }

    #[test]
    fn deleting_removes_the_discussion_and_refuses_a_busy_one() {
        let dir = repo("plain");
        let mut s = open(&dir);
        let id = s.create_discussion(None, None, false);
        let busy = s.create_discussion(None, None, false);
        s.discussion_mut(&busy).unwrap().busy = true;
        s.delete_discussion(&id).unwrap();
        assert!(s.discussion(&id).is_err());
        assert!(s.delete_discussion(&id).is_err());
        assert!(s.delete_discussion(&busy).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn deleting_a_findings_discussion_dismisses_the_finding_for_good() {
        let dir = repo("finding");
        let mut s = open(&dir);
        let diag = ToolDiagnostic { path: FilePath::new("a.rs").unwrap(), line: 2, end_line: 2, level: "warning".into(), title: "unused".into(), detail: String::new() };
        s.set_tool_findings(FindingSource::Command, Some(&CommandName::new("lint").unwrap()), vec![diag]);
        let id = s.state.discussions.iter().find(|d| d.finding.is_some()).unwrap().id.clone();
        s.delete_discussion(&id).unwrap();
        assert_eq!(s.state.findings[0].status, FindingStatus::Dismissed);
        assert!(s.state.discussions.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn comments_of_a_deleted_discussion_are_not_read_again() {
        let dir = repo("remote");
        let mut s = open(&dir);
        let note = |id: u64| RemoteNote { id: RemoteNoteId::new(id), author: "bob".into(), body: "hm".into(), at: 0 };
        let thread = || RemoteDiscussion { thread: RemoteThread::GitHubConversation, anchor: None, resolved: false, notes: vec![note(7)] };
        assert_eq!(s.merge_remote(vec![thread()]), 1);
        let id = s.state.discussions[0].id.clone();
        s.delete_discussion(&id).unwrap();
        assert_eq!(s.merge_remote(vec![thread()]), 0);
        assert!(s.state.discussions.is_empty());
        let mut again = thread();
        again.notes.push(note(8));
        assert_eq!(s.merge_remote(vec![again]), 1, "a new comment is new");
        assert_eq!(s.state.discussions[0].messages.len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
