use super::{Anchor, Chunk};
use crate::diff::{FileDiff, Hunk, Side};
use crate::domain::{ChunkId, FilePath, HunkId};
use std::collections::HashSet;

/// The lines a step or a conversation is about: a hunk and the index of a line in it.
type Footprint = HashSet<(HunkId, usize)>;

/// Finds where code went when the steps were planned again, so what belongs to the code (conversations,
/// the step the reviewer was on) follows it to its new step.
pub(super) struct Rehome<'a> {
    files: &'a [FileDiff],
    chunks: &'a [Chunk],
    prints: Vec<Footprint>,
}

impl<'a> Rehome<'a> {
    pub fn new(files: &'a [FileDiff], chunks: &'a [Chunk]) -> Self {
        let prints = chunks.iter().map(|c| chunk_footprint(files, c)).collect();
        Self { files, chunks, prints }
    }

    /// The new step for something that was in `home`: `home` itself when it is still there, else the
    /// step holding most of `anchor`'s lines, then most of `home`'s lines, then a step of the same file.
    pub fn step(&self, home: &Chunk, anchor: Option<&Anchor>) -> Option<ChunkId> {
        if self.chunks.iter().any(|c| c.id == home.id) {
            return Some(home.id.clone());
        }
        anchor
            .and_then(|a| self.best(&anchor_footprint(self.files, a)))
            .or_else(|| self.best(&chunk_footprint(self.files, home)))
            .or_else(|| {
                let paths: HashSet<&FilePath> = anchor.map(|a| &a.path).into_iter().chain(home.hunks.iter().map(|r| &r.path)).collect();
                self.chunks.iter().find(|c| c.hunks.iter().any(|r| paths.contains(&r.path))).map(|c| c.id.clone())
            })
    }

    /// The step sharing the most lines with `print`, the earlier one on a tie; none when no step shares any.
    fn best(&self, print: &Footprint) -> Option<ChunkId> {
        let mut best: Option<(usize, &Chunk)> = None;
        for (chunk, mine) in self.chunks.iter().zip(&self.prints) {
            let shared = print.iter().filter(|l| mine.contains(*l)).count();
            if shared > best.map_or(0, |(n, _)| n) {
                best = Some((shared, chunk));
            }
        }
        best.map(|(_, c)| c.id.clone())
    }
}

fn hunk<'f>(files: &'f [FileDiff], id: &HunkId) -> Option<&'f Hunk> {
    files.iter().flat_map(|f| f.hunks.iter()).find(|h| &h.id == id)
}

fn chunk_footprint(files: &[FileDiff], chunk: &Chunk) -> Footprint {
    let mut out = Footprint::new();
    for r in &chunk.hunks {
        let Some(h) = hunk(files, &r.id) else { continue };
        let range = r.part.map_or(0..h.lines.len(), |p| p.range().start.min(h.lines.len())..p.range().end.min(h.lines.len()));
        out.extend(range.map(|i| (h.id.clone(), i)));
    }
    out
}

fn anchor_footprint(files: &[FileDiff], a: &Anchor) -> Footprint {
    let mut out = Footprint::new();
    for h in files.iter().flat_map(|f| f.hunks.iter()).filter(|h| h.path == a.path) {
        for (i, l) in h.lines.iter().enumerate() {
            let no = match a.side {
                Side::Old => l.old_no,
                Side::New => l.new_no,
            };
            if no.is_some_and(|n| (a.start..=a.end).contains(&n)) {
                out.insert((h.id.clone(), i));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::{DiffLine, FileStatus, LineKind};
    use crate::review::{ChunkOrigin, HunkPart, HunkRef};

    fn added(no: u32) -> DiffLine {
        DiffLine { kind: LineKind::Added, old_no: None, new_no: Some(no), text: format!("line {no}") }
    }

    /// `a.rs` with one hunk of added lines 1..=6, `b.rs` with one of added line 1.
    fn files() -> Vec<FileDiff> {
        let file = |path: &str, id: &str, lines: Vec<DiffLine>| FileDiff {
            path: FilePath::new(path).unwrap(),
            old_path: None,
            status: FileStatus::Modified,
            binary: false,
            hunks: vec![Hunk { id: HunkId::from_content(id, "", 0), path: FilePath::new(path).unwrap(), old_start: 1, old_len: 0, new_start: 1, new_len: lines.len() as u32, lines }],
        };
        vec![file("a.rs", "a", (1..=6).map(added).collect()), file("b.rs", "b", vec![added(1)])]
    }

    fn step(id: &str, refs: Vec<HunkRef>) -> Chunk {
        Chunk { id: ChunkId::from_raw(id), title: id.into(), summary: String::new(), hunks: refs, origin: ChunkOrigin::Ai, notes: Vec::new(), group: None }
    }

    fn part(files: &[FileDiff], file: usize, from: u32, to: u32) -> HunkRef {
        HunkRef::of_part(&files[file].hunks[0], HunkPart::new(from, to).unwrap())
    }

    fn anchor(start: u32, end: u32) -> Anchor {
        Anchor { path: FilePath::new("a.rs").unwrap(), side: Side::New, start, end, excerpt: String::new(), outdated: false }
    }

    #[test]
    fn a_step_still_planned_keeps_what_it_had() {
        let f = files();
        let old = step("kept", vec![HunkRef::of(&f[1].hunks[0])]);
        let new = vec![step("x", vec![HunkRef::of(&f[0].hunks[0])]), old.clone()];
        assert_eq!(Rehome::new(&f, &new).step(&old, Some(&anchor(1, 2))), Some(ChunkId::from_raw("kept")));
    }

    #[test]
    fn a_conversation_on_lines_goes_to_the_step_now_holding_them() {
        let f = files();
        let old = step("old", vec![HunkRef::of(&f[0].hunks[0])]);
        let new = vec![step("top", vec![part(&f, 0, 0, 3)]), step("bottom", vec![part(&f, 0, 3, 6)])];
        assert_eq!(Rehome::new(&f, &new).step(&old, Some(&anchor(5, 6))), Some(ChunkId::from_raw("bottom")));
    }

    #[test]
    fn a_conversation_about_a_step_goes_where_most_of_its_code_went() {
        let f = files();
        let old = step("old", vec![part(&f, 0, 1, 6)]);
        let new = vec![step("small", vec![part(&f, 0, 0, 2)]), step("large", vec![part(&f, 0, 2, 6)])];
        assert_eq!(Rehome::new(&f, &new).step(&old, None), Some(ChunkId::from_raw("large")));
    }

    #[test]
    fn code_no_step_holds_any_more_stays_with_its_file() {
        let f = files();
        let gone = step("old", vec![HunkRef { id: HunkId::from_content("gone", "", 0), path: FilePath::new("b.rs").unwrap(), old_start: 1, old_len: 0, part: None }]);
        let new = vec![step("a", vec![HunkRef::of(&f[0].hunks[0])]), step("b", vec![HunkRef::of(&f[1].hunks[0])])];
        assert_eq!(Rehome::new(&f, &new).step(&gone, None), Some(ChunkId::from_raw("b")));
    }
}
