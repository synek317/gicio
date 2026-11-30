//! Turning the reviewer's edits of a file into suggestions on lines of the request's latest
//! commit, which its author can apply from the forge's page.

use super::super::Forge;
use crate::diff::{diff_ops, split_lines, DiffOptions};
use similar::DiffTag;

/// Lines `start..=end` (1-based) of the request's latest commit, and what the reviewer made of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub start: u32,
    pub end: u32,
    pub original: Vec<String>,
    pub replacement: Vec<String>,
}

/// One suggestion per run of changed lines between `old` (the commit) and `new` (the edited file).
/// An insertion is anchored to the line before it (or after it, at the top of the file), since a
/// suggestion has to replace at least one line. Nothing for a file that was empty.
pub fn suggestions(old: &str, new: &str) -> Vec<Suggestion> {
    let (ol, nl) = (split_lines(old), split_lines(new));
    if ol.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut run: Option<(usize, usize, usize, usize)> = None;
    for op in diff_ops(&ol, &nl, DiffOptions::default()) {
        let (o, n) = (op.old_range(), op.new_range());
        if op.tag() == DiffTag::Equal {
            out.extend(run.take().map(|r| suggestion(&ol, &nl, r)));
        } else {
            run = Some(match run {
                Some((o0, _, n0, _)) => (o0, o.end, n0, n.end),
                None => (o.start, o.end, n.start, n.end),
            });
        }
    }
    out.extend(run.map(|r| suggestion(&ol, &nl, r)));
    out
}

fn line(l: &str) -> String {
    l.trim_end_matches('\n').trim_end_matches('\r').to_string()
}

fn suggestion(ol: &[&str], nl: &[&str], (o0, o1, n0, n1): (usize, usize, usize, usize)) -> Suggestion {
    let added: Vec<String> = nl[n0..n1].iter().map(|l| line(l)).collect();
    if o1 > o0 {
        return Suggestion { start: o0 as u32 + 1, end: o1 as u32, original: ol[o0..o1].iter().map(|l| line(l)).collect(), replacement: added };
    }
    // A pure insertion: keep the neighbouring line and add the new ones next to it.
    let (at, keep) = if o0 > 0 { (o0, line(ol[o0 - 1])) } else { (1, line(ol[0])) };
    let replacement = if o0 > 0 { std::iter::once(keep.clone()).chain(added).collect() } else { added.into_iter().chain([keep.clone()]).collect() };
    Suggestion { start: at as u32, end: at as u32, original: vec![keep], replacement }
}

impl Suggestion {
    /// The comment that carries it. GitHub's goes on the whole range; GitLab's on its last line,
    /// reaching back over the others.
    pub fn body(&self, forge: Forge) -> String {
        let longest = self.replacement.iter().map(|l| longest_backticks(l)).max().unwrap_or(0);
        let fence = "`".repeat(longest.max(2) + 1);
        let kind = match forge {
            Forge::GitHub => "suggestion".to_string(),
            Forge::GitLab => format!("suggestion:-{}+0", self.end - self.start),
        };
        let lines: String = self.replacement.iter().map(|l| format!("{l}\n")).collect();
        format!("{fence}{kind}\n{lines}{fence}")
    }

    /// The first line the comment goes on: GitLab comments on one line only.
    pub fn first_line(&self, forge: Forge) -> u32 {
        match forge {
            Forge::GitHub => self.start,
            Forge::GitLab => self.end,
        }
    }

    /// As a diff, for a general comment when it cannot go on its lines.
    pub fn as_diff(&self, path: &str) -> String {
        let removed = self.original.iter().map(|l| format!("-{l}\n"));
        let added = self.replacement.iter().map(|l| format!("+{l}\n"));
        format!("`{path}`, line {}:\n```diff\n{}```", self.start, removed.chain(added).collect::<String>())
    }
}

fn longest_backticks(l: &str) -> usize {
    l.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(start: u32, end: u32, original: &[&str], replacement: &[&str]) -> Suggestion {
        Suggestion { start, end, original: original.iter().map(|l| l.to_string()).collect(), replacement: replacement.iter().map(|l| l.to_string()).collect() }
    }

    #[test]
    fn replacements_and_deletions_cover_the_old_lines() {
        assert_eq!(suggestions("a\nb\nc\nd\n", "a\nB\nc\n"), vec![s(2, 2, &["b"], &["B"]), s(4, 4, &["d"], &[])]);
        assert_eq!(suggestions("a\nb\nc\n", "a\nx\ny\nz\n"), vec![s(2, 3, &["b", "c"], &["x", "y", "z"])]);
    }

    #[test]
    fn insertions_keep_a_neighbouring_line() {
        assert_eq!(suggestions("a\nb\n", "a\nnew\nb\n"), vec![s(1, 1, &["a"], &["a", "new"])]);
        assert_eq!(suggestions("a\n", "top\na\n"), vec![s(1, 1, &["a"], &["top", "a"])]);
        assert_eq!(suggestions("a", "a\nb\n"), vec![s(1, 1, &["a"], &["a", "b"])]);
        assert!(suggestions("", "a\n").is_empty());
        assert!(suggestions("a\n", "a\n").is_empty());
    }

    #[test]
    fn bodies_for_each_forge() {
        let x = s(3, 5, &["a", "b", "c"], &["x"]);
        assert_eq!(x.body(Forge::GitHub), "```suggestion\nx\n```");
        assert_eq!(x.body(Forge::GitLab), "```suggestion:-2+0\nx\n```");
        assert_eq!((x.first_line(Forge::GitHub), x.first_line(Forge::GitLab)), (3, 5));
        assert_eq!(s(1, 1, &["a"], &[]).body(Forge::GitHub), "```suggestion\n```");
        assert_eq!(s(1, 1, &["a"], &["let s = \"```\";"]).body(Forge::GitHub), "````suggestion\nlet s = \"```\";\n````");
        assert_eq!(x.as_diff("a.rs"), "`a.rs`, line 3:\n```diff\n-a\n-b\n-c\n+x\n```");
    }
}
