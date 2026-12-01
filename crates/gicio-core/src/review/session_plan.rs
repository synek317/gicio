use super::{Chunk, ChunkOrigin, Coverage, HunkRef, PlannedChunk, Session, StepHomes};
use crate::domain::ChunkId;
use std::collections::HashMap;

/// The feature under which changes wait while the AI is still planning them.
pub const PENDING_GROUP: &str = "Still being planned";

/// Ids given to the steps of a plan while it streams in, reused when it is applied again (with more
/// steps, or in the end), so the step on screen and conversations about it stay with it.
#[derive(Debug, Default)]
pub struct PlanIds {
    ids: HashMap<String, ChunkId>,
    /// Where the conversations were before this plan started.
    homes: StepHomes,
}

impl PlanIds {
    fn get(&mut self, key: String, new: impl FnOnce() -> ChunkId) -> ChunkId {
        self.ids.entry(key).or_insert_with(new).clone()
    }
}

impl Session {
    /// Shows a plan: the steps kept, the AI's steps so far, then the steps made without it. What none of
    /// them covers becomes, while the plan is not `done`, one step per file under [`PENDING_GROUP`];
    /// in the end, one "Remaining changes" step.
    pub fn apply_streamed_plan(&mut self, keep: Vec<Chunk>, ai: &[PlannedChunk], extra: &[PlannedChunk], done: bool, ids: &mut PlanIds) {
        let files = std::mem::take(&mut self.files);
        let mut coverage = Coverage::new(files.iter().flat_map(|f| f.hunks.iter()));
        for c in &keep {
            for r in &c.hunks {
                coverage.claim(&r.id, r.part);
            }
        }
        let mut chunks = keep;
        let planned = ai.iter().enumerate().map(|(i, p)| (format!("ai:{i}"), p)).chain(extra.iter().map(|p| (format!("extra:{}", p.title), p)));
        for (key, p) in planned {
            let refs: Vec<HunkRef> = p.items.iter().flat_map(|i| coverage.claim(&i.hunk, i.part)).collect();
            if refs.is_empty() {
                continue;
            }
            let id = ids.get(key, || self.state.next_chunk_id());
            chunks.push(Chunk { id, title: p.title.clone(), summary: p.summary.clone(), hunks: refs, origin: ChunkOrigin::Ai, notes: p.notes.clone(), group: p.group.clone() });
        }
        let leftovers = coverage.leftovers();
        if done {
            if !leftovers.is_empty() {
                let id = ids.get("remaining".into(), || self.state.next_chunk_id());
                chunks.push(Chunk { id, title: "Remaining changes".into(), summary: "Lines the planner did not place anywhere.".into(), hunks: leftovers, origin: ChunkOrigin::Fallback, notes: Vec::new(), group: None });
            }
        } else {
            for refs in by_file(leftovers) {
                let path = refs[0].path.clone();
                let id = ids.get(format!("pending:{path}"), || self.state.next_chunk_id());
                let summary = "The AI is still planning this part. You can review it already: your marks stay when it lands in a planned step.".into();
                chunks.push(Chunk { id, title: path.to_string(), summary, hunks: refs, origin: ChunkOrigin::Fallback, notes: Vec::new(), group: Some(PENDING_GROUP.into()) });
            }
        }
        self.files = files;
        self.replace_chunks(chunks, &mut ids.homes);
        self.state.planned_by_ai |= done;
        self.touch();
    }
}

/// Consecutive refs of one file together.
fn by_file(refs: Vec<HunkRef>) -> Vec<Vec<HunkRef>> {
    let mut out: Vec<Vec<HunkRef>> = Vec::new();
    for r in refs {
        match out.last_mut() {
            Some(last) if last[0].path == r.path => last.push(r),
            _ => out.push(vec![r]),
        }
    }
    out
}
