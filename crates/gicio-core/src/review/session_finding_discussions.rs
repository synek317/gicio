//! Every finding starts a discussion at its code right away, so it is talked through like any other
//! comment. Running the tool again finds the same problems' discussions again instead of starting
//! new ones; a problem no longer reported closes its discussion.

use super::{Anchor, Author, Discussion, DiscussionStatus, Finding, FindingKey, FindingLink, FindingSource, FindingStatus, Message, MessageKind, Session, Severity};
use crate::diff::Side;
use super::FindingId;
use crate::domain::{ChunkId, DiscussionId, FilePath};
use anyhow::Result;
use std::collections::HashSet;

type FindingIdSet = HashSet<FindingId>;

/// Who reported a finding, as the discussion names it.
fn reporter(f: &Finding) -> String {
    match f.source {
        FindingSource::Ai => "the AI review".into(),
        FindingSource::Clippy => "clippy".into(),
        FindingSource::Dotnet => "dotnet build".into(),
        FindingSource::Command => f.command.as_ref().map_or_else(|| "a command".into(), |c| format!("`{c}`")),
        FindingSource::Intent => "the check against the description".into(),
    }
}

/// The discussion's first message: the finding itself.
fn opening(f: &Finding) -> String {
    let severity = match f.severity {
        Severity::Error => "Error",
        Severity::Warning => "Warning",
        Severity::Info => "Note",
    };
    let mut body = format!("**{severity} from {}:** {}", reporter(f), f.title.trim());
    let detail = f.detail.trim();
    if !detail.is_empty() {
        // What a tool printed keeps its layout; what the AI wrote is Markdown already.
        let prose = matches!(f.source, FindingSource::Ai | FindingSource::Intent);
        body.push_str(&if prose { format!("\n\n{detail}") } else { format!("\n\n```\n{detail}\n```") });
    }
    body
}

const fn open(status: FindingStatus) -> bool {
    matches!(status, FindingStatus::Open | FindingStatus::Fixing)
}

/// Whether anyone talked in the discussion besides gicio's own notes.
fn talked(d: &Discussion) -> bool {
    d.messages.iter().any(|m| matches!(m.author, Author::Human | Author::Ai { .. } | Author::Remote { .. }))
}

impl Session {
    /// The step that shows line `line` of `path` (on `side`), if one does.
    fn step_at(&self, path: &FilePath, side: Side, line: u32) -> Option<ChunkId> {
        self.state.chunks.iter().find_map(|c| {
            c.hunks.iter().any(|r| {
                let Some(h) = self.hunk(&r.id).filter(|h| &h.path == path) else { return false };
                let lines = match r.part {
                    Some(p) => h.lines.get(p.range()).unwrap_or_default(),
                    None => &h.lines[..],
                };
                lines.iter().any(|l| (if side == Side::New { l.new_no } else { l.old_no }) == Some(line))
            })
            .then(|| c.id.clone())
        })
    }

    fn anchor_of(f: &Finding) -> Anchor {
        Anchor { path: f.path.clone(), side: f.side, start: f.line, end: f.end_line.max(f.line), excerpt: f.code.clone(), outdated: f.outdated }
    }

    /// Starts a discussion for each open finding that has none, finds the discussions of findings
    /// reported again (a tool run again gives them new ids) and closes those of findings no longer
    /// reported. A finding the reviewer dismissed stays dismissed when it is reported again unchanged.
    pub(super) fn sync_finding_discussions(&mut self) {
        let ids: FindingIdSet = self.state.findings.iter().map(|f| f.id.clone()).collect();
        let mut linked: FindingIdSet = self.state.discussions.iter().filter_map(|d| d.finding.as_ref()).map(|l| l.id.clone()).filter(|id| ids.contains(id)).collect();
        let mut dismiss = Vec::new();
        let mut discussions = std::mem::take(&mut self.state.discussions);
        for d in discussions.iter_mut() {
            let Some(link) = d.finding.clone() else { continue };
            if ids.contains(&link.id) {
                continue;
            }
            let near = d.anchor.as_ref().map_or(0, |a| a.start);
            let again = self.state.findings.iter().filter(|f| !linked.contains(&f.id) && FindingKey::of(f) == link.key).min_by_key(|f| f.line.abs_diff(near));
            match again {
                Some(f) => {
                    linked.insert(f.id.clone());
                    d.finding = Some(FindingLink::of(f));
                    d.anchor = Some(Self::anchor_of(f));
                    if d.status == DiscussionStatus::Resolved && f.status == FindingStatus::Open {
                        dismiss.push(f.id.clone());
                    }
                }
                None if d.status == DiscussionStatus::Open => {
                    d.messages.push(Message::new(Author::System, MessageKind::Text, "Not reported any more."));
                    if talked(d) {
                        // A conversation of its own now; a finding reported later starts another one.
                        d.finding = None;
                    } else {
                        d.status = DiscussionStatus::Resolved;
                    }
                }
                None => {}
            }
        }
        self.state.discussions = discussions;
        for f in self.state.findings.iter_mut().filter(|f| dismiss.contains(&f.id)) {
            f.status = FindingStatus::Dismissed;
        }
        let fresh: Vec<Finding> = self.state.findings.iter().filter(|f| open(f.status) && !f.outdated && !linked.contains(&f.id)).cloned().collect();
        for f in fresh {
            let step = self.step_at(&f.path, f.side, f.line);
            let id = self.state.next_discussion_id();
            let mut d = Discussion { id, chunk: step, anchor: Some(Self::anchor_of(&f)), status: DiscussionStatus::Open, allow_edits: true, messages: Vec::new(), busy: false, remote: None, ai: None, finding: Some(FindingLink::of(&f)) };
            d.messages.push(Message::new(Author::System, MessageKind::Text, opening(&f)));
            self.state.discussions.push(d);
        }
        self.touch();
    }

    /// The discussions of findings follow their findings: dismissed or fixed resolves it, opened
    /// again reopens it.
    pub(super) fn follow_finding_status(&mut self, ids: &FindingIdSet, status: FindingStatus) {
        let to = match status {
            FindingStatus::Dismissed | FindingStatus::Fixed => DiscussionStatus::Resolved,
            FindingStatus::Open => DiscussionStatus::Open,
            FindingStatus::Fixing => return,
        };
        for d in self.state.discussions.iter_mut().filter(|d| d.finding.as_ref().is_some_and(|l| ids.contains(&l.id))) {
            d.status = to;
        }
    }

    /// Resolves or reopens a discussion. Resolving one of a finding dismisses the finding (it was
    /// dealt with); reopening it opens the finding again.
    pub fn set_discussion_status(&mut self, id: &DiscussionId, status: DiscussionStatus) -> Result<()> {
        let d = self.discussion_mut(id)?;
        d.status = status;
        let Some(link) = d.finding.clone() else { return Ok(()) };
        if let Some(f) = self.state.findings.iter_mut().find(|f| f.id == link.id) {
            match (status, f.status) {
                (DiscussionStatus::Resolved, FindingStatus::Open) => f.status = FindingStatus::Dismissed,
                (DiscussionStatus::Open, FindingStatus::Dismissed) => f.status = FindingStatus::Open,
                _ => {}
            }
        }
        self.touch();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::AiBackend;
    use crate::domain::GitRef;
    use crate::stage::StageMode;
    use crate::tools::{CommandName, ToolDiagnostic};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn repo(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gicio-test-finding-discussions-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| assert!(Command::new("git").current_dir(&dir).args(args).output().unwrap().status.success());
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@t"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\nfn unused() {}\nfn other() {}\n").unwrap();
        dir
    }

    fn open_session(dir: &Path) -> Session {
        Session::open(dir, GitRef::new("HEAD").unwrap(), AiBackend::default(), StageMode::Memory).unwrap()
    }

    fn diag(line: u32, title: &str) -> ToolDiagnostic {
        ToolDiagnostic { path: FilePath::new("a.rs").unwrap(), line, end_line: line, level: "warning".into(), title: title.into(), detail: "  --> a.rs".into() }
    }

    fn run(s: &mut Session, diags: Vec<ToolDiagnostic>) {
        s.set_tool_findings(FindingSource::Command, Some(&CommandName::new("lint").unwrap()), diags);
    }

    fn of_findings(s: &Session) -> Vec<&Discussion> {
        s.state.discussions.iter().filter(|d| d.finding.is_some()).collect()
    }

    #[test]
    fn a_finding_starts_a_discussion_at_its_code_without_asking_the_ai() {
        let dir = repo("start");
        let mut s = open_session(&dir);
        run(&mut s, vec![diag(2, "unused function")]);
        let ds = of_findings(&s);
        assert_eq!(ds.len(), 1);
        let a = ds[0].anchor.as_ref().unwrap();
        assert_eq!((a.start, a.excerpt.as_str()), (2, "fn unused() {}"));
        assert!(ds[0].chunk.is_some());
        assert!(ds[0].messages[0].body.contains("unused function") && ds[0].messages[0].body.contains("`lint`"));
        assert!(!ds[0].awaits_answer() && !ds[0].busy);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn running_the_command_again_keeps_one_discussion_per_problem() {
        let dir = repo("again");
        let mut s = open_session(&dir);
        run(&mut s, vec![diag(2, "unused function")]);
        let first = of_findings(&s)[0].id.clone();
        run(&mut s, vec![diag(2, "unused function"), diag(3, "unused function")]);
        let ds = of_findings(&s);
        assert_eq!(ds.len(), 2);
        assert_eq!(ds[0].id, first);
        assert_eq!(ds[0].finding.as_ref().unwrap().id, s.state.findings[0].id);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_problem_no_longer_reported_closes_its_discussion() {
        let dir = repo("gone");
        let mut s = open_session(&dir);
        run(&mut s, vec![diag(2, "unused function")]);
        run(&mut s, vec![]);
        assert_eq!(of_findings(&s)[0].status, DiscussionStatus::Resolved);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_dismissed_problem_stays_dismissed_when_reported_again() {
        let dir = repo("dismissed");
        let mut s = open_session(&dir);
        run(&mut s, vec![diag(2, "unused function")]);
        let d = of_findings(&s)[0].id.clone();
        s.set_discussion_status(&d, DiscussionStatus::Resolved).unwrap();
        assert_eq!(s.state.findings[0].status, FindingStatus::Dismissed);
        run(&mut s, vec![diag(2, "unused function")]);
        assert_eq!(s.state.findings[0].status, FindingStatus::Dismissed);
        assert_eq!(of_findings(&s).len(), 1);
        s.set_finding_status(&[s.state.findings[0].id.clone()], FindingStatus::Open);
        assert_eq!(s.discussion(&d).unwrap().status, DiscussionStatus::Open);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
