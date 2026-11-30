//! GitLab: merge request discussions map one to one onto review threads.

use super::super::PullRequestUrl;
use super::timestamp::unix_seconds;
use super::{cli, CommentTarget, GitLabDiscussionId, Posted, RemoteAnchor, RemoteDiscussion, RemoteNote, RemoteNoteId, RemoteThread};
use crate::diff::Side;
use crate::domain::{CommitId, FilePath};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Discussion {
    id: String,
    notes: Vec<Note>,
}

#[derive(Deserialize)]
struct Author {
    username: String,
}

#[derive(Deserialize)]
struct Note {
    id: u64,
    body: String,
    author: Option<Author>,
    created_at: String,
    #[serde(default)]
    system: bool,
    #[serde(default)]
    resolvable: bool,
    #[serde(default)]
    resolved: bool,
    position: Option<Position>,
}

#[derive(Deserialize)]
struct Position {
    head_sha: Option<String>,
    old_path: Option<String>,
    new_path: Option<String>,
    old_line: Option<u32>,
    new_line: Option<u32>,
    line_range: Option<LineRange>,
}

#[derive(Deserialize)]
struct LineRange {
    start: RangeEnd,
}

#[derive(Deserialize)]
struct RangeEnd {
    old_line: Option<u32>,
    new_line: Option<u32>,
}

#[derive(Deserialize)]
struct MergeRequest {
    diff_refs: Option<DiffRefs>,
}

#[derive(Deserialize)]
struct DiffRefs {
    base_sha: String,
    start_sha: String,
    head_sha: String,
}

#[derive(Deserialize)]
struct CreatedNote {
    id: u64,
}

#[derive(Deserialize)]
struct CreatedDiscussion {
    id: String,
    notes: Vec<CreatedNote>,
}

/// `projects/group%2Fproject/merge_requests/12`
fn base(pr: &PullRequestUrl) -> String {
    format!("projects/{}/merge_requests/{}", pr.project().as_str().replace('/', "%2F"), pr.number())
}

/// `head` is the commit the review shows: lines placed on another one are outdated here.
pub fn fetch(pr: &PullRequestUrl, head: &CommitId) -> Result<Vec<RemoteDiscussion>> {
    let raw: Vec<Discussion> = cli::get_all(pr, &format!("{}/discussions?per_page=100", base(pr)))?;
    Ok(raw.into_iter().filter_map(|d| convert(d, head)).collect())
}

fn convert(d: Discussion, head: &CommitId) -> Option<RemoteDiscussion> {
    let id = GitLabDiscussionId::new(&d.id).ok()?;
    let notes: Vec<&Note> = d.notes.iter().filter(|n| !n.system).collect();
    let first = notes.first()?;
    let anchor = first.position.as_ref().and_then(|p| anchor(p, head));
    let resolvable: Vec<&&Note> = notes.iter().filter(|n| n.resolvable).collect();
    let resolved = !resolvable.is_empty() && resolvable.iter().all(|n| n.resolved);
    let notes = notes
        .iter()
        .map(|n| RemoteNote { id: RemoteNoteId::new(n.id), author: n.author.as_ref().map(|a| a.username.clone()).unwrap_or_else(|| "ghost".into()), body: n.body.clone(), at: unix_seconds(&n.created_at).unwrap_or(0) })
        .collect();
    Some(RemoteDiscussion { thread: RemoteThread::GitLabDiscussion { id }, anchor, resolved, notes })
}

/// The review names a file by its path in the request's latest commit on both sides (as GitHub
/// does), so a renamed file's old-side lines stay with its diff.
fn anchor(p: &Position, head: &CommitId) -> Option<RemoteAnchor> {
    let path = p.new_path.as_deref().or(p.old_path.as_deref())?;
    let (side, end) = match (p.new_line, p.old_line) {
        (Some(l), _) => (Side::New, l),
        (None, Some(l)) => (Side::Old, l),
        (None, None) => return None,
    };
    let start = p.line_range.as_ref().and_then(|r| if side == Side::New { r.start.new_line } else { r.start.old_line }).unwrap_or(end).min(end);
    let outdated = side == Side::New && p.head_sha.as_deref().is_some_and(|h| h != head.as_str());
    Some(RemoteAnchor { path: FilePath::new(path).ok()?, side, start, end, outdated })
}

pub fn post(pr: &PullRequestUrl, target: &CommentTarget, body: &str, head: &CommitId) -> Result<Posted> {
    let b = base(pr);
    match target {
        CommentTarget::Reply(RemoteThread::GitLabDiscussion { id }) => {
            let note: CreatedNote = cli::post(pr, &format!("{b}/discussions/{}/notes", id.as_str()), &json!({ "body": body }))?;
            Ok(Posted { note: RemoteNoteId::new(note.id), thread: RemoteThread::GitLabDiscussion { id: id.clone() } })
        }
        CommentTarget::Reply(_) => bail!("this discussion is on GitHub, not on GitLab"),
        CommentTarget::General => create(pr, &b, json!({ "body": body })),
        CommentTarget::Inline(p) => {
            let mr: MergeRequest = cli::get(pr, &b)?;
            let refs = mr.diff_refs.context("GitLab has not prepared the diff of this merge request yet; try again in a moment")?;
            if refs.head_sha != head.as_str() {
                bail!("{} has newer commits than this review shows: open its URL again to update, then post.", pr.label());
            }
            let (new_line, old_line) = if p.side == Side::New { (Some(p.end), p.paired) } else { (p.paired, Some(p.end)) };
            let old_path = p.old_path.as_ref().unwrap_or(&p.path);
            let position = json!({
                "position_type": "text",
                "base_sha": refs.base_sha,
                "start_sha": refs.start_sha,
                "head_sha": refs.head_sha,
                "old_path": old_path.as_str(),
                "new_path": p.path.as_str(),
                "new_line": new_line,
                "old_line": old_line,
            });
            create(pr, &b, json!({ "body": body, "position": position }))
        }
    }
}

fn create(pr: &PullRequestUrl, base: &str, request: serde_json::Value) -> Result<Posted> {
    let d: CreatedDiscussion = cli::post(pr, &format!("{base}/discussions"), &request)?;
    let note = d.notes.first().context("GitLab returned an empty discussion")?;
    Ok(Posted { note: RemoteNoteId::new(note.id), thread: RemoteThread::GitLabDiscussion { id: GitLabDiscussionId::new(&d.id)? } })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head() -> CommitId {
        CommitId::new(&"a".repeat(40)).unwrap()
    }

    #[test]
    fn diff_notes_get_lines_and_system_notes_are_dropped() {
        let raw: Vec<Discussion> = serde_json::from_str(&format!(
            r#"[
            {{"id":"ab12","notes":[
                {{"id":1,"body":"multi","author":{{"username":"ann"}},"created_at":"2024-01-01T00:00:00.000Z","resolvable":true,"resolved":true,
                  "position":{{"head_sha":"{a}","old_path":"x.go","new_path":"x.go","old_line":null,"new_line":12,"line_range":{{"start":{{"old_line":null,"new_line":10}},"end":{{"old_line":null,"new_line":12}}}}}}}},
                {{"id":2,"body":"added 1 commit","author":{{"username":"bot"}},"created_at":"2024-01-01T00:00:00Z","system":true}}
            ]}},
            {{"id":"cd34","notes":[{{"id":3,"body":"general","author":null,"created_at":"2024-01-01T00:00:00Z","position":null}}]}},
            {{"id":"ef56","notes":[{{"id":4,"body":"only system","author":null,"created_at":"2024-01-01T00:00:00Z","system":true}}]}},
            {{"id":"0a","notes":[{{"id":5,"body":"old","author":null,"created_at":"2024-01-01T00:00:00Z","position":{{"head_sha":"bbbb","old_path":"y.go","new_path":"y.go","old_line":null,"new_line":3}}}}]}}
        ]"#,
            a = "a".repeat(40)
        ))
        .unwrap();
        let d: Vec<RemoteDiscussion> = raw.into_iter().filter_map(|d| convert(d, &head())).collect();
        assert_eq!(d.len(), 3);
        assert_eq!(d[0].anchor, Some(RemoteAnchor { path: FilePath::new("x.go").unwrap(), side: Side::New, start: 10, end: 12, outdated: false }));
        assert!(d[0].resolved);
        assert_eq!(d[0].notes.len(), 1);
        assert!(d[1].anchor.is_none() && !d[1].resolved);
        assert!(d[2].anchor.as_ref().unwrap().outdated);
    }

    #[test]
    fn removed_lines_of_renamed_files_use_the_new_name() {
        let p: Position = serde_json::from_str(r#"{"head_sha":null,"old_path":"old.go","new_path":"new.go","old_line":7,"new_line":null}"#).unwrap();
        assert_eq!(anchor(&p, &head()), Some(RemoteAnchor { path: FilePath::new("new.go").unwrap(), side: Side::Old, start: 7, end: 7, outdated: false }));
    }

    #[test]
    fn project_paths_are_encoded() {
        let pr = PullRequestUrl::parse("https://gitlab.com/g/sub/p/-/merge_requests/4").unwrap();
        assert_eq!(base(&pr), "projects/g%2Fsub%2Fp/merge_requests/4");
    }
}
