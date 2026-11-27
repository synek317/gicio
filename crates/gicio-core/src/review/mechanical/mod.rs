//! Changes found without AI that need no line-by-line review: whitespace-only edits, code moved
//! unchanged and import changes. They become one step, so the AI plans only the rest.

mod formatting;
mod imports;
mod moved;

use super::{Note, PlannedChunk, PlannedItem};
use crate::diff::{Hunk, LineKind, Side};
use formatting::is_formatting_only;
use imports::is_imports_only;
use moved::moved_pairs;

/// Splits off the mechanical hunks: returns the hunks left to plan and, when there are any mechanical
/// ones, the step that holds them.
pub fn split_mechanical(hunks: Vec<Hunk>) -> (Vec<Hunk>, Option<PlannedChunk>) {
    let pairs = moved_pairs(&hunks);
    let in_move = |i: usize| pairs.iter().any(|&(a, b)| a == i || b == i);
    let formatting: Vec<usize> = (0..hunks.len()).filter(|&i| !in_move(i) && is_formatting_only(&hunks[i])).collect();
    let imports: Vec<usize> = (0..hunks.len()).filter(|&i| !in_move(i) && !formatting.contains(&i) && is_imports_only(&hunks[i])).collect();
    let order: Vec<usize> = formatting.iter().copied().chain(pairs.iter().flat_map(|&(a, b)| [a, b])).chain(imports.iter().copied()).collect();
    if order.is_empty() {
        return (hunks, None);
    }
    let notes = pairs.iter().flat_map(|&(from, to)| move_notes(&hunks[from], &hunks[to])).collect();
    let chunk = PlannedChunk {
        title: "Mechanical changes".into(),
        summary: summary(formatting.len(), pairs.len(), imports.len()),
        items: order.iter().map(|&i| PlannedItem { hunk: hunks[i].id.clone(), part: None }).collect(),
        notes,
        group: None,
    };
    let rest = hunks.into_iter().enumerate().filter(|(i, _)| !order.contains(i)).map(|(_, h)| h).collect();
    (rest, Some(chunk))
}

fn summary(formatting: usize, moved: usize, imports: usize) -> String {
    let mut parts = Vec::new();
    if formatting > 0 {
        parts.push(format!("{formatting} whitespace-only hunk(s)"));
    }
    if moved > 0 {
        parts.push(format!("{moved} block(s) of code moved unchanged (apart from indentation; the notes say where each went)"));
    }
    if imports > 0 {
        parts.push(format!("{imports} hunk(s) that only change imports"));
    }
    format!("Found without AI: {}. Nothing here changes behaviour by itself; skim and accept (Shift+A).", parts.join(", "))
}

/// A note on each end of a move, pointing at the other end.
fn move_notes(from: &Hunk, to: &Hunk) -> Vec<Note> {
    let first = |h: &Hunk, kind: LineKind| h.lines.iter().find(|l| l.kind == kind).cloned();
    let (Some(old), Some(new)) = (first(from, LineKind::Removed), first(to, LineKind::Added)) else { return Vec::new() };
    let (Some(old_no), Some(new_no)) = (old.old_no, new.new_no) else { return Vec::new() };
    vec![
        Note { path: from.path.clone(), side: Side::Old, line: old_no, text: format!("Moved unchanged to `{}:{new_no}`.", to.path), code: old.text, outdated: false },
        Note { path: to.path.clone(), side: Side::New, line: new_no, text: format!("Moved here unchanged from `{}:{old_no}`.", from.path), code: new.text, outdated: false },
    ]
}

/// A hunk from lines written like a diff (`+added`, `-removed`, ` context`), numbered from 1.
#[cfg(test)]
pub(super) fn test_hunk(path: &str, lines: &[&str]) -> Hunk {
    use crate::diff::DiffLine;
    use crate::domain::{FilePath, HunkId};
    let (mut old, mut new) = (1, 1);
    let lines: Vec<DiffLine> = lines
        .iter()
        .map(|l| {
            let (kind, text) = match l.split_at(l.chars().next().map_or(0, char::len_utf8)) {
                ("+", t) => (LineKind::Added, t),
                ("-", t) => (LineKind::Removed, t),
                (_, t) => (LineKind::Context, t),
            };
            let old_no = (kind != LineKind::Added).then(|| (old, old += 1).0);
            let new_no = (kind != LineKind::Removed).then(|| (new, new += 1).0);
            DiffLine { kind, old_no, new_no, text: text.to_string() }
        })
        .collect();
    Hunk { id: HunkId::from_content(path, &lines.iter().map(|l| l.text.as_str()).collect::<String>(), 0), path: FilePath::new(path).unwrap(), old_start: 1, old_len: old - 1, new_start: 1, new_len: new - 1, lines }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mechanical_hunks_get_their_own_step_and_the_rest_is_left_to_plan() {
        let hunks = vec![
            test_hunk("src/a.rs", &["-fn f(a:u32) {}", "+fn f(a: u32) {}"]),
            test_hunk("src/a.rs", &["+use std::fmt;"]),
            test_hunk("src/a.rs", &["-let x = 1;", "+let x = 2;"]),
            test_hunk("src/old.rs", &["-fn g() {", "-    h();", "-}"]),
            test_hunk("src/new.rs", &["+fn g() {", "+    h();", "+}"]),
        ];
        let ids: Vec<_> = hunks.iter().map(|h| h.id.clone()).collect();
        let (rest, chunk) = split_mechanical(hunks);
        let chunk = chunk.expect("a mechanical step");
        assert_eq!(rest.iter().map(|h| h.id.clone()).collect::<Vec<_>>(), vec![ids[2].clone()]);
        let items: Vec<_> = chunk.items.iter().map(|i| i.hunk.clone()).collect();
        assert_eq!(items, vec![ids[0].clone(), ids[3].clone(), ids[4].clone(), ids[1].clone()]);
        assert_eq!(chunk.notes.len(), 2);
        assert!(chunk.notes[0].text.contains("src/new.rs:1"));
        assert!(chunk.summary.contains("1 whitespace-only") && chunk.summary.contains("1 block(s)") && chunk.summary.contains("1 hunk(s) that only change imports"));
    }

    #[test]
    fn nothing_mechanical_leaves_everything_to_plan() {
        let (rest, chunk) = split_mechanical(vec![test_hunk("src/a.rs", &["-a();", "+b();"])]);
        assert_eq!(rest.len(), 1);
        assert!(chunk.is_none());
    }
}
