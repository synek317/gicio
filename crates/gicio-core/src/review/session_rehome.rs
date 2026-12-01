use super::rehome::Rehome;
use super::{Chunk, Session};
use crate::domain::DiscussionId;
use std::collections::HashMap;

/// The step each conversation was in before planning started. A plan that streams in replaces the
/// steps many times; following the code from where it was at first keeps a conversation about a whole
/// step from drifting with each intermediate plan.
#[derive(Debug, Default)]
pub struct StepHomes(HashMap<DiscussionId, Chunk>);

impl StepHomes {
    /// Records the step of every conversation not recorded yet.
    fn remember(&mut self, s: &Session) {
        for t in &s.state.discussions {
            if self.0.contains_key(&t.id) {
                continue;
            }
            if let Some(c) = t.chunk.as_ref().and_then(|c| s.chunk(c)) {
                self.0.insert(t.id.clone(), c.clone());
            }
        }
    }
}

impl Session {
    /// Puts `chunks` in place of the steps. Marks belong to lines and stay as they are; conversations
    /// and the step the reviewer was on follow their code to the step that now holds it.
    pub(super) fn replace_chunks(&mut self, chunks: Vec<Chunk>, homes: &mut StepHomes) {
        homes.remember(self);
        let last = self.state.last_chunk.as_ref().and_then(|c| self.chunk(c)).cloned();
        let rehome = Rehome::new(&self.files, &chunks);
        for t in &mut self.state.discussions {
            if let Some(home) = homes.0.get(&t.id)
                && let Some(step) = rehome.step(home, t.anchor.as_ref())
            {
                t.chunk = Some(step);
            }
        }
        if let Some(step) = last.and_then(|c| rehome.step(&c, None)) {
            self.state.last_chunk = Some(step);
        }
        self.state.chunks = chunks;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::AiBackend;
    use crate::diff::Side;
    use crate::domain::{ChunkId, FilePath, GitRef};
    use crate::review::{Anchor, FileSplit, LineKey, MarkStatus, PlannedChunk, PlannedItem};
    use crate::stage::StageMode;
    use std::process::Command;

    /// A review of new lines in `src/a.rs` and `src/b.rs`, one step per file.
    fn open() -> Session {
        let dir = std::env::temp_dir().join(format!("gicio-test-rehome-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let git = |args: &[&str]| assert!(Command::new("git").current_dir(&dir).args(args).output().unwrap().status.success());
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@t"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("src/a.rs"), "fn a() {}\n").unwrap();
        std::fs::write(dir.join("src/b.rs"), "fn b() {}\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        std::fs::write(dir.join("src/a.rs"), "fn a() {}\nfn a2() {}\n").unwrap();
        std::fs::write(dir.join("src/b.rs"), "fn b() {}\nfn b2() {}\n").unwrap();
        Session::open(&dir, GitRef::new("HEAD").unwrap(), AiBackend::default(), StageMode::Memory).unwrap()
    }

    fn step_of(s: &Session, path: &str) -> ChunkId {
        s.state.chunks.iter().find(|c| c.hunks.iter().any(|r| r.path.as_str() == path)).unwrap().id.clone()
    }

    #[test]
    fn planning_again_keeps_marks_and_moves_conversations_with_their_code() {
        let mut s = open();
        let (a, b) = (FilePath::new("src/a.rs").unwrap(), FilePath::new("src/b.rs").unwrap());
        let marked = LineKey { path: a.clone(), side: Side::New, line: 2 };
        s.set_marks(vec![marked.clone()], Some(MarkStatus::Deferred));
        let about_step = s.create_discussion(Some(step_of(&s, "src/a.rs")), None, false);
        let anchor = Anchor { path: b.clone(), side: Side::New, start: 2, end: 2, excerpt: "fn b2() {}".into(), outdated: false };
        let on_lines = s.create_discussion(Some(step_of(&s, "src/a.rs")), Some(anchor), false);
        let chunk = |s: &Session, t: &DiscussionId| s.discussion(t).unwrap().chunk.clone().unwrap();

        let hunk = |p: &FilePath| s.file(p).unwrap().hunks[0].id.clone();
        let planned = |title: &str, p: &FilePath| PlannedChunk { title: title.into(), summary: String::new(), items: vec![PlannedItem { hunk: hunk(p), part: None }], notes: Vec::new(), group: None };
        let plan = vec![planned("b first", &b), planned("then a", &a)];
        s.apply_plan(Vec::new(), plan, true);
        assert_eq!(chunk(&s, &about_step), step_of(&s, "src/a.rs"));
        assert_eq!(chunk(&s, &on_lines), step_of(&s, "src/b.rs"), "a conversation on lines follows the lines, not its old step");
        assert_eq!(s.state.marks.status(&marked), Some(MarkStatus::Deferred));

        s.plan_by_files(FileSplit::Directory);
        let whole = s.state.chunks[0].id.clone();
        assert_eq!(s.state.chunks.len(), 1);
        assert_eq!((chunk(&s, &about_step), chunk(&s, &on_lines)), (whole.clone(), whole));
        assert_eq!(s.state.marks.status(&marked), Some(MarkStatus::Deferred));
        std::fs::remove_dir_all(s.state.repo.path()).unwrap();
    }
}
