//! A changed file of the review copy as a unified diff against the checked out commit: for the AI
//! writing a commit message, and for changes that cannot become suggestions on lines.

use super::{LocalChange, LocalChangeKind};
use crate::domain::{CommitId, FilePath, RepoRoot};
use crate::git;
use anyhow::{Context, Result};
use similar::TextDiff;

/// The file as committed in `head` (empty when it is new there) and as it is on disk (empty when
/// deleted). `None` for a binary file.
pub fn texts(root: &RepoRoot, head: &CommitId, c: &LocalChange) -> Result<Option<(String, String)>> {
    let old = match c.kind {
        LocalChangeKind::Added => Vec::new(),
        _ => git::show_file(root, head, c.old_path.as_ref().unwrap_or(&c.path))?,
    };
    let new = match c.kind {
        LocalChangeKind::Deleted => Vec::new(),
        _ => std::fs::read(root.join(&c.path)).with_context(|| format!("cannot read {}", c.path))?,
    };
    Ok(match (String::from_utf8(old), String::from_utf8(new)) {
        (Ok(o), Ok(n)) if !o.contains('\0') && !n.contains('\0') => Some((o, n)),
        _ => None,
    })
}

pub fn file_diff(root: &RepoRoot, head: &CommitId, c: &LocalChange) -> Result<String> {
    Ok(match texts(root, head, c)? {
        Some((old, new)) => render(c.old_path.as_ref().unwrap_or(&c.path), &c.path, &old, &new),
        None => format!("Binary file {} changed\n", c.path.as_str()),
    })
}

fn render(old_path: &FilePath, path: &FilePath, old: &str, new: &str) -> String {
    TextDiff::from_lines(old, new).unified_diff().context_radius(3).header(&format!("a/{}", old_path.as_str()), &format!("b/{}", path.as_str())).to_string()
}

/// Every change, one diff after another.
pub fn all(root: &RepoRoot, head: &CommitId, changes: &[LocalChange]) -> Result<String> {
    changes.iter().map(|c| file_diff(root, head, c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_a_unified_diff() {
        let p = FilePath::new("a.rs").unwrap();
        assert_eq!(render(&p, &p, "a\nb\n", "a\nc\n"), "--- a/a.rs\n+++ b/a.rs\n@@ -1,2 +1,2 @@\n a\n-b\n+c\n");
    }
}
