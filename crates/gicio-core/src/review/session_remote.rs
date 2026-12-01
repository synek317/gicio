//! The comments of the pull or merge request under review, as discussions of the review: read
//! from the forge, and the reviewer's (or the AI's) messages posted back.

use super::{locate, Anchor, Author, Message, MessageKind, Session, Discussion, DiscussionStatus};
use crate::diff::Side;
use crate::domain::{DiscussionId, FilePath, GitRef};
use crate::git;
use crate::pull_request::comments::{paired_line, CommentTarget, InlinePosition, Posted, RemoteDiscussion, RemoteNoteId};
use anyhow::{bail, Context, Result};
use std::collections::HashSet;

impl Session {
    /// Adds what is new on the forge: new discussions become discussions, new comments messages of
    /// theirs. A resolved discussion with a new comment opens again. Returns how many comments are new.
    pub fn merge_remote(&mut self, discussions: Vec<RemoteDiscussion>) -> usize {
        // Comments of discussions deleted here count as known: they stay deleted.
        let mut known: HashSet<RemoteNoteId> = self.state.discussions.iter().flat_map(|t| t.messages.iter().filter_map(|m| m.remote)).chain(self.state.forgotten_remote_notes.iter().copied()).collect();
        let mut added = 0;
        for d in discussions {
            let messages: Vec<Message> = d
                .notes
                .into_iter()
                .filter(|n| known.insert(n.id))
                .map(|n| Message { at: n.at, remote: Some(n.id), ..Message::new(Author::Remote { login: n.author }, MessageKind::Text, n.body.trim()) })
                .collect();
            if messages.is_empty() {
                continue;
            }
            added += messages.len();
            if let Some(t) = self.state.discussions.iter_mut().find(|t| t.remote.as_ref() == Some(&d.thread)) {
                t.messages.extend(messages);
                if t.status == DiscussionStatus::Resolved {
                    t.status = DiscussionStatus::Open;
                }
                continue;
            }
            let anchor = d.anchor.map(|a| {
                let excerpt = if a.outdated { String::new() } else { self.committed_excerpt(&a.path, a.side, a.start, a.end) };
                Anchor { path: a.path, side: a.side, start: a.start, end: a.end, excerpt, outdated: a.outdated }
            });
            let id = self.state.next_discussion_id();
            let status = if d.resolved { DiscussionStatus::Resolved } else { DiscussionStatus::Open };
            self.state.discussions.push(Discussion { id, chunk: None, anchor, status, allow_edits: true, messages, busy: false, remote: Some(d.thread), ai: None, finding: None });
        }
        if added > 0 {
            // Forge lines count in the request's commits; local edits may have moved the code.
            self.relocate_anchors();
            self.touch();
        }
        added
    }

    /// The code on lines `start..=end` as committed: in the checked-out commit (new side) or the base.
    fn committed_excerpt(&self, path: &FilePath, side: Side, start: u32, end: u32) -> String {
        let text = self.committed_text(path, side).unwrap_or_default();
        text.lines().skip(start.saturating_sub(1) as usize).take((end.max(start) - start + 1) as usize).collect::<Vec<_>>().join("\n")
    }

    /// `path` names the file in the diff; on the old side a renamed file is read by its old name.
    fn committed_text(&self, path: &FilePath, side: Side) -> Option<String> {
        let (commit, path) = match side {
            Side::Old => (self.state.base_commit.clone(), self.file(path).and_then(|f| f.old_path.as_ref()).unwrap_or(path)),
            Side::New => (git::resolve_commit(&self.state.repo, &GitRef::new("HEAD").ok()?).ok()?, path),
        };
        String::from_utf8(git::show_file(&self.state.repo, &commit, path).ok()?).ok()
    }

    /// Where message `index` of `discussion` goes on the pull or merge request, and its text.
    pub fn comment_target(&self, discussion: &DiscussionId, index: usize) -> Result<(CommentTarget, String)> {
        if self.state.pull_request.is_none() {
            bail!("this review is not of a pull or merge request");
        }
        let t = self.discussion(discussion)?;
        let m = t.messages.get(index).context("no such message")?;
        if m.remote.is_some() {
            bail!("this message is already on the pull request");
        }
        if m.kind != MessageKind::Text || !matches!(m.author, Author::Human | Author::Ai { .. }) {
            bail!("only your messages and the AI's answers can be posted");
        }
        let target = match (&t.remote, &t.anchor) {
            (Some(r), _) => CommentTarget::Reply(r.clone()),
            (None, Some(a)) => CommentTarget::Inline(self.inline_position(a)?),
            (None, None) => CommentTarget::General,
        };
        Ok((target, m.body.clone()))
    }

    /// The anchor's lines as the forge counts them: in the checked-out commit, not the working
    /// tree (which may have local edits), or in the base.
    fn inline_position(&self, a: &Anchor) -> Result<InlinePosition> {
        if a.outdated {
            bail!("The code of this discussion has changed, so it has no place on the pull request any more.");
        }
        let old_path = self.file(&a.path).and_then(|f| f.old_path.clone());
        let base = self.committed_text(&a.path, Side::Old).unwrap_or_default();
        let head = self.committed_text(&a.path, Side::New).unwrap_or_default();
        let start = match a.side {
            Side::Old => a.start,
            Side::New if a.excerpt.trim().is_empty() => a.start,
            Side::New => {
                let lines: Vec<String> = head.lines().map(str::to_string).collect();
                locate(&lines, &a.excerpt, a.start).context("These lines are not in the pull request: they were changed here (by you or the AI) after it was fetched.")?
            }
        };
        let end = start + (a.end - a.start);
        Ok(InlinePosition { path: a.path.clone(), old_path, side: a.side, start, end, paired: paired_line(&base, &head, a.side, end) })
    }

    /// Remembers that message `index` of `discussion` is now on the forge, and which discussion it is.
    pub fn mark_posted(&mut self, discussion: &DiscussionId, index: usize, posted: Posted) -> Result<()> {
        let t = self.discussion_mut(discussion)?;
        t.remote.get_or_insert(posted.thread);
        t.messages.get_mut(index).context("no such message")?.remote = Some(posted.note);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::AiBackend;
    use crate::pull_request::comments::{RemoteAnchor, RemoteNote, RemoteThread};
    use crate::pull_request::{PullRequestInfo, PullRequestUrl};
    use crate::stage::StageMode;
    use std::path::PathBuf;
    use std::process::Command;

    /// A request that adds `fn reviewed()` to `a.rs`, checked out, with a local line added on top.
    fn repo(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gicio-test-remote-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| assert!(Command::new("git").current_dir(&dir).args(args).output().unwrap().status.success());
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@t"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\nfn reviewed() {}\n").unwrap();
        git(&["commit", "-qam", "the request"]);
        std::fs::write(dir.join("a.rs"), "// local\nfn a() {}\nfn reviewed() {}\n").unwrap();
        dir
    }

    fn open(name: &str) -> Session {
        let mut s = Session::open(&repo(name), GitRef::new("HEAD~1").unwrap(), AiBackend::default(), StageMode::Memory).unwrap();
        s.state.pull_request = Some(PullRequestInfo { url: PullRequestUrl::parse("https://github.com/o/r/pull/1").unwrap(), title: None });
        s
    }

    fn note(id: u64, body: &str) -> RemoteNote {
        RemoteNote { id: RemoteNoteId::new(id), author: "ann".into(), body: body.into(), at: 1 }
    }

    fn on_line_2(notes: Vec<RemoteNote>, resolved: bool) -> RemoteDiscussion {
        let anchor = RemoteAnchor { path: FilePath::new("a.rs").unwrap(), side: Side::New, start: 2, end: 2, outdated: false };
        RemoteDiscussion { thread: RemoteThread::GitHubReview { root: RemoteNoteId::new(1) }, anchor: Some(anchor), resolved, notes }
    }

    #[test]
    fn comments_follow_their_code_and_are_merged_once() {
        let mut s = open("merge");
        assert_eq!(s.merge_remote(vec![on_line_2(vec![note(1, "why?")], true)]), 1);
        let t = &s.state.discussions[0];
        let a = t.anchor.as_ref().unwrap();
        assert_eq!((a.start, a.excerpt.as_str()), (3, "fn reviewed() {}"));
        assert_eq!(t.status, DiscussionStatus::Resolved);
        assert!(matches!(&t.messages[0].author, Author::Remote { login } if login == "ann"));

        assert_eq!(s.merge_remote(vec![on_line_2(vec![note(1, "why?"), note(2, "ping")], true)]), 1);
        assert_eq!(s.state.discussions.len(), 1);
        assert_eq!(s.state.discussions[0].messages.len(), 2);
        assert_eq!(s.state.discussions[0].status, DiscussionStatus::Open);
    }

    #[test]
    fn new_discussions_are_placed_on_committed_lines_then_replied_to() {
        let mut s = open("post");
        let at = |s: &Session, line: u32| Anchor { path: FilePath::new("a.rs").unwrap(), side: Side::New, start: line, end: line, excerpt: s.excerpt_of(&FilePath::new("a.rs").unwrap(), Side::New, line, line), outdated: false };
        let added = s.create_discussion(None, Some(at(&s, 3)), false);
        s.push_message(&added, Message::new(Author::Human, MessageKind::Text, "rename?")).unwrap();
        let unchanged = s.create_discussion(None, Some(at(&s, 2)), false);
        s.push_message(&unchanged, Message::new(Author::Human, MessageKind::Text, "ok")).unwrap();

        let (target, body) = s.comment_target(&added, 0).unwrap();
        assert_eq!(body, "rename?");
        assert!(matches!(target, CommentTarget::Inline(InlinePosition { start: 2, end: 2, paired: None, .. })));
        assert!(matches!(s.comment_target(&unchanged, 0).unwrap().0, CommentTarget::Inline(InlinePosition { end: 1, paired: Some(1), .. })));

        let root = RemoteThread::GitHubReview { root: RemoteNoteId::new(77) };
        s.mark_posted(&added, 0, Posted { note: RemoteNoteId::new(77), thread: root.clone() }).unwrap();
        assert!(s.comment_target(&added, 0).is_err());
        s.push_message(&added, Message::new(Author::Human, MessageKind::Text, "more")).unwrap();
        assert_eq!(s.comment_target(&added, 1).unwrap().0, CommentTarget::Reply(root));
    }

    #[test]
    fn only_reviews_of_requests_post_and_only_real_messages() {
        let mut s = open("guards");
        let t = s.create_discussion(None, None, false);
        s.push_message(&t, Message::new(Author::System, MessageKind::Text, "note")).unwrap();
        assert!(s.comment_target(&t, 0).is_err());
        s.push_message(&t, Message::new(Author::Human, MessageKind::Text, "general")).unwrap();
        assert_eq!(s.comment_target(&t, 1).unwrap().0, CommentTarget::General);
        s.state.pull_request = None;
        assert!(s.comment_target(&t, 1).is_err());
    }
}
