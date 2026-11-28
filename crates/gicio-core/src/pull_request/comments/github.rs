//! GitHub: comments on code (grouped into threads by the comment they reply to), and the
//! Conversation tab (plain comments and the text of submitted reviews) as one more discussion.

use super::super::PullRequestUrl;
use super::timestamp::unix_seconds;
use super::{cli, CommentTarget, Posted, RemoteAnchor, RemoteDiscussion, RemoteNote, RemoteNoteId, RemoteThread};
use crate::diff::Side;
use crate::domain::{CommitId, FilePath};
use anyhow::Result;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct User {
    login: String,
}

#[derive(Deserialize)]
struct ReviewComment {
    id: u64,
    in_reply_to_id: Option<u64>,
    path: String,
    /// `None` once the code changed (outdated); then `original_line` is where it was.
    line: Option<u32>,
    original_line: Option<u32>,
    start_line: Option<u32>,
    original_start_line: Option<u32>,
    side: Option<String>,
    body: String,
    user: Option<User>,
    created_at: String,
}

#[derive(Deserialize)]
struct IssueComment {
    id: u64,
    body: Option<String>,
    user: Option<User>,
    created_at: String,
}

#[derive(Deserialize)]
struct Review {
    id: u64,
    body: Option<String>,
    state: String,
    user: Option<User>,
    submitted_at: Option<String>,
}

#[derive(Deserialize)]
struct Created {
    id: u64,
}

fn base(pr: &PullRequestUrl) -> String {
    format!("repos/{}", pr.project())
}

fn note(id: u64, user: Option<User>, body: String, at: &str) -> RemoteNote {
    RemoteNote { id: RemoteNoteId::new(id), author: user.map(|u| u.login).unwrap_or_else(|| "ghost".into()), body, at: unix_seconds(at).unwrap_or(0) }
}

pub fn fetch(pr: &PullRequestUrl) -> Result<Vec<RemoteDiscussion>> {
    let (b, n) = (base(pr), pr.number());
    let code: Vec<ReviewComment> = cli::get_all(pr, &format!("{b}/pulls/{n}/comments?per_page=100"))?;
    let plain: Vec<IssueComment> = cli::get_all(pr, &format!("{b}/issues/{n}/comments?per_page=100"))?;
    let reviews: Vec<Review> = cli::get_all(pr, &format!("{b}/pulls/{n}/reviews?per_page=100"))?;
    Ok(group(code, plain, reviews))
}

fn group(code: Vec<ReviewComment>, plain: Vec<IssueComment>, reviews: Vec<Review>) -> Vec<RemoteDiscussion> {
    let mut out: Vec<RemoteDiscussion> = Vec::new();
    for c in code {
        let root = c.in_reply_to_id.unwrap_or(c.id);
        let n = note(c.id, c.user, c.body, &c.created_at);
        if let Some(d) = out.iter_mut().find(|d| d.thread == RemoteThread::GitHubReview { root: RemoteNoteId::new(root) }) {
            d.notes.push(n);
            continue;
        }
        let side = if c.side.as_deref() == Some("LEFT") { Side::Old } else { Side::New };
        let (end, outdated) = match (c.line, c.original_line) {
            (Some(l), _) => (Some(l), false),
            (None, l) => (l, true),
        };
        let start = if outdated { c.original_start_line } else { c.start_line };
        let anchor = match (FilePath::new(&c.path), end) {
            (Ok(path), Some(end)) => Some(RemoteAnchor { path, side, start: start.unwrap_or(end).min(end), end, outdated }),
            _ => None,
        };
        out.push(RemoteDiscussion { thread: RemoteThread::GitHubReview { root: RemoteNoteId::new(root) }, anchor, resolved: false, notes: vec![n] });
    }
    let mut conversation: Vec<RemoteNote> = plain.into_iter().filter_map(|c| Some(note(c.id, c.user, c.body.filter(|b| !b.trim().is_empty())?, &c.created_at))).collect();
    for r in reviews {
        let Some(body) = r.body.filter(|b| !b.trim().is_empty()) else { continue };
        let verdict = match r.state.as_str() {
            "APPROVED" => "**Approved.** ",
            "CHANGES_REQUESTED" => "**Changes requested.** ",
            _ => "",
        };
        conversation.push(note(r.id, r.user, format!("{verdict}{body}"), r.submitted_at.as_deref().unwrap_or("")));
    }
    conversation.sort_by_key(|n| n.at);
    if !conversation.is_empty() {
        out.push(RemoteDiscussion { thread: RemoteThread::GitHubConversation, anchor: None, resolved: false, notes: conversation });
    }
    out
}

pub fn post(pr: &PullRequestUrl, target: &CommentTarget, body: &str, head: &CommitId) -> Result<Posted> {
    let (b, n) = (base(pr), pr.number());
    let (path, request, thread) = match target {
        CommentTarget::Reply(RemoteThread::GitHubReview { root }) => (format!("{b}/pulls/{n}/comments/{root}/replies"), json!({ "body": body }), Some(RemoteThread::GitHubReview { root: *root })),
        CommentTarget::Reply(RemoteThread::GitHubConversation) | CommentTarget::General => (format!("{b}/issues/{n}/comments"), json!({ "body": body }), Some(RemoteThread::GitHubConversation)),
        CommentTarget::Reply(RemoteThread::GitLabDiscussion { .. }) => anyhow::bail!("this discussion is on GitLab, not on GitHub"),
        CommentTarget::Inline(p) => {
            let side = if p.side == Side::Old { "LEFT" } else { "RIGHT" };
            let mut request = json!({ "body": body, "commit_id": head.as_str(), "path": p.path.as_str(), "line": p.end, "side": side });
            if p.start < p.end {
                request["start_line"] = json!(p.start);
                request["start_side"] = json!(side);
            }
            (format!("{b}/pulls/{n}/comments"), request, None)
        }
    };
    let created: Created = cli::post(pr, &path, &request)?;
    let note = RemoteNoteId::new(created.id);
    Ok(Posted { note, thread: thread.unwrap_or(RemoteThread::GitHubReview { root: note }) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(json: &str) -> Vec<ReviewComment> {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn groups_replies_and_keeps_outdated_lines() {
        let c = code(
            r#"[
            {"id":1,"in_reply_to_id":null,"path":"src/a.rs","line":12,"original_line":10,"start_line":10,"original_start_line":null,"side":"RIGHT","body":"why?","user":{"login":"ann"},"created_at":"2024-01-01T00:00:00Z"},
            {"id":2,"in_reply_to_id":1,"path":"src/a.rs","line":12,"original_line":10,"start_line":null,"original_start_line":null,"side":"RIGHT","body":"because","user":{"login":"bob"},"created_at":"2024-01-01T00:01:00Z"},
            {"id":3,"in_reply_to_id":null,"path":"src/b.rs","line":null,"original_line":4,"start_line":null,"original_start_line":null,"side":"LEFT","body":"old","user":null,"created_at":"2024-01-01T00:02:00Z"}
        ]"#,
        );
        let d = group(c, vec![], vec![]);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].notes.len(), 2);
        assert_eq!(d[0].anchor, Some(RemoteAnchor { path: FilePath::new("src/a.rs").unwrap(), side: Side::New, start: 10, end: 12, outdated: false }));
        let a = d[1].anchor.as_ref().unwrap();
        assert!(a.outdated && a.side == Side::Old && a.start == 4 && a.end == 4);
        assert_eq!(d[1].notes[0].author, "ghost");
    }

    #[test]
    fn conversation_has_comments_and_review_texts_in_order() {
        let plain: Vec<IssueComment> = serde_json::from_str(r#"[{"id":7,"body":"LGTM?","user":{"login":"ann"},"created_at":"2024-01-02T00:00:00Z"},{"id":8,"body":"","user":{"login":"ann"},"created_at":"2024-01-02T00:00:00Z"}]"#).unwrap();
        let reviews: Vec<Review> = serde_json::from_str(r#"[{"id":9,"body":"Nice","state":"APPROVED","user":{"login":"bob"},"submitted_at":"2024-01-01T00:00:00Z"},{"id":10,"body":"","state":"COMMENTED","user":{"login":"bob"},"submitted_at":"2024-01-03T00:00:00Z"}]"#).unwrap();
        let d = group(vec![], plain, reviews);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].thread, RemoteThread::GitHubConversation);
        let bodies: Vec<&str> = d[0].notes.iter().map(|n| n.body.as_str()).collect();
        assert_eq!(bodies, ["**Approved.** Nice", "LGTM?"]);
    }
}
