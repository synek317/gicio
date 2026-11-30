//! Handing the reviewer's edits to the request's author as comments: each changed run of lines
//! becomes a suggestion on those lines, which the author can apply from the forge's page. What
//! cannot go on lines (new, deleted, renamed or binary files, lines outside the request's diff)
//! goes into one general comment as a diff, together with the reviewer's own comment.

use super::super::comments::{self, paired_line, CommentTarget, InlinePosition};
use super::super::worktree::BASE_REF;
use super::super::PullRequestUrl;
use super::suggestions::{suggestions, Suggestion};
use super::{local_changes, unified, LocalChange, LocalChangeKind, ReviewNote};
use crate::diff::Side;
use crate::domain::{CommitId, GitRef, RepoRoot};
use crate::git;
use anyhow::{bail, Context, Result};

/// Posts the suggestions on the request at `head` (the review copy's checked out commit, which the
/// forge must still have as the request's latest); returns what happened.
pub fn post(root: &RepoRoot, pr: &PullRequestUrl, note: Option<&ReviewNote>, head: &CommitId) -> Result<Vec<String>> {
    let changes = local_changes::list(root)?;
    if changes.is_empty() {
        bail!("the review copy has no changes to suggest");
    }
    let base = git::resolve_commit(root, &GitRef::new(BASE_REF)?)?;
    let mut placed = 0;
    let mut leftovers = Vec::new();
    for c in &changes {
        let texts = match c.kind {
            LocalChangeKind::Modified => unified::texts(root, head, c)?,
            _ => None,
        };
        let Some((old, new)) = texts else {
            leftovers.push(format!("```diff\n{}```", unified::file_diff(root, head, c)?));
            continue;
        };
        // Lines the request did not change need their number in the branch-off commit too.
        let in_base = git::show_file(root, &base, &c.path).ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
        for s in suggestions(&old, &new) {
            match post_one(pr, c, &s, &in_base, &old, head) {
                Ok(()) => placed += 1,
                Err(_) => leftovers.push(s.as_diff(c.path.as_str())),
            }
        }
    }
    let mut done = Vec::new();
    if placed > 0 {
        done.push(format!("Posted {placed} suggestion(s) on lines of {}", pr.label()));
    }
    if let Some(body) = general_comment(note, &leftovers) {
        comments::post(pr, &CommentTarget::General, &body, head).with_context(|| format!("{}, but the general comment failed", done.first().cloned().unwrap_or_else(|| "Nothing was posted".into())))?;
        done.push(match leftovers.len() {
            0 => "Posted your comment".to_string(),
            n => format!("Posted a comment with {n} change(s) that could not go on lines of the diff"),
        });
    }
    Ok(done)
}

fn post_one(pr: &PullRequestUrl, c: &LocalChange, s: &Suggestion, base: &str, head_text: &str, head: &CommitId) -> Result<()> {
    let start = s.first_line(pr.forge());
    let position = InlinePosition { path: c.path.clone(), old_path: None, side: Side::New, start, end: s.end, paired: paired_line(base, head_text, Side::New, s.end) };
    comments::post(pr, &CommentTarget::Inline(position), &s.body(pr.forge()), head).map(|_| ())
}

fn general_comment(note: Option<&ReviewNote>, leftovers: &[String]) -> Option<String> {
    let mut parts: Vec<String> = note.map(|n| n.as_str().to_string()).into_iter().collect();
    if !leftovers.is_empty() {
        parts.push(format!("Suggested changes that could not go on lines of the diff:\n\n{}", leftovers.join("\n\n")));
    }
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn general_comment_only_when_there_is_something_to_say() {
        assert!(general_comment(None, &[]).is_none());
        let note = ReviewNote::new("See below").unwrap();
        assert_eq!(general_comment(Some(&note), &[]).unwrap(), "See below");
        let body = general_comment(Some(&note), &["A".into(), "B".into()]).unwrap();
        assert!(body.starts_with("See below\n\nSuggested changes") && body.ends_with("A\n\nB"));
    }
}
