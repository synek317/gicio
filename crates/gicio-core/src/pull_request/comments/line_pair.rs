use crate::diff::Side;
use similar::{DiffTag, TextDiff};

/// Line `line` (1-based) on `side`, on the other side, when that line is unchanged between `old`
/// and `new`; `None` when it was added or removed.
pub fn paired_line(old: &str, new: &str, side: Side, line: u32) -> Option<u32> {
    let diff = TextDiff::from_lines(old, new);
    let at = line.checked_sub(1)? as usize;
    diff.ops().iter().filter(|op| op.tag() == DiffTag::Equal).find_map(|op| {
        let (old_r, new_r) = (op.old_range(), op.new_range());
        let (here, there) = if side == Side::New { (new_r, old_r) } else { (old_r, new_r) };
        here.contains(&at).then(|| (there.start + (at - here.start) + 1) as u32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_unchanged_lines_only() {
        let (old, new) = ("a\nb\nc\n", "a\nx\nb\nc\n");
        assert_eq!(paired_line(old, new, Side::New, 1), Some(1));
        assert_eq!(paired_line(old, new, Side::New, 2), None);
        assert_eq!(paired_line(old, new, Side::New, 3), Some(2));
        assert_eq!(paired_line(old, new, Side::Old, 3), Some(4));
        assert_eq!(paired_line(old, new, Side::Old, 9), None);
    }
}
