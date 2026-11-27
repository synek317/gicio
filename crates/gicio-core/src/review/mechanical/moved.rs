//! Code moved elsewhere unchanged: a hunk that only removes a block and one that only adds it back.

use crate::diff::{Hunk, LineKind};

/// A moved block must be at least this many non-blank lines, so a lone `}` is not a "move".
const MIN_LINES: usize = 3;

/// Pairs (index of the hunk removing a block, index of the hunk adding the same block), each hunk in at
/// most one pair. Lines are compared without their indentation.
pub fn moved_pairs(hunks: &[Hunk]) -> Vec<(usize, usize)> {
    let added: Vec<(usize, Vec<&str>)> = hunks.iter().enumerate().filter_map(|(i, h)| Some((i, block(h, LineKind::Added)?))).collect();
    let mut taken = vec![false; added.len()];
    let mut pairs = Vec::new();
    for (i, h) in hunks.iter().enumerate() {
        let Some(removed) = block(h, LineKind::Removed) else { continue };
        if let Some(k) = added.iter().enumerate().position(|(k, (_, b))| !taken[k] && *b == removed) {
            taken[k] = true;
            pairs.push((i, added[k].0));
        }
    }
    pairs
}

/// The non-blank changed lines of `h`, trimmed, when all of them are of `kind` and there are enough.
fn block(h: &Hunk, kind: LineKind) -> Option<Vec<&str>> {
    let changed: Vec<_> = h.lines.iter().filter(|l| l.kind != LineKind::Context).collect();
    if changed.iter().any(|l| l.kind != kind) {
        return None;
    }
    let lines: Vec<&str> = changed.iter().map(|l| l.text.trim()).filter(|t| !t.is_empty()).collect();
    (lines.len() >= MIN_LINES).then_some(lines)
}

#[cfg(test)]
mod tests {
    use super::super::test_hunk;
    use super::*;

    #[test]
    fn a_block_removed_in_one_file_and_added_in_another_is_a_move() {
        let hunks = [
            test_hunk("src/a.rs", &[" mod x;", "-fn moved() {", "-    work();", "-}"]),
            test_hunk("src/b.rs", &[" mod y;", "+    fn moved() {", "+        work();", "+    }"]),
        ];
        assert_eq!(moved_pairs(&hunks), vec![(0, 1)]);
    }

    #[test]
    fn an_edited_block_is_not_a_move() {
        let hunks = [
            test_hunk("src/a.rs", &["-fn moved() {", "-    work();", "-}"]),
            test_hunk("src/b.rs", &["+fn moved() {", "+    work(1);", "+}"]),
        ];
        assert!(moved_pairs(&hunks).is_empty());
    }

    #[test]
    fn short_blocks_and_mixed_hunks_are_not_moves() {
        let hunks = [
            test_hunk("src/a.rs", &["-}", "-"]),
            test_hunk("src/b.rs", &["+}"]),
            test_hunk("src/c.rs", &["-a();", "-b();", "-c();", "+d();"]),
            test_hunk("src/d.rs", &["+a();", "+b();", "+c();"]),
        ];
        assert!(moved_pairs(&hunks).is_empty());
    }

    #[test]
    fn each_added_block_pairs_once() {
        let body = ["-a();", "-b();", "-c();"];
        let hunks = [test_hunk("src/a.rs", &body), test_hunk("src/b.rs", &body), test_hunk("src/c.rs", &["+a();", "+b();", "+c();"])];
        assert_eq!(moved_pairs(&hunks), vec![(0, 2)]);
    }
}
