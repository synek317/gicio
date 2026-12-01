use crate::command_error::CommandError;
use crate::jobs::{run_added_ai_job, run_ai_job, JobId, JobKind, JobStatus};
use crate::off_main::off_main;
use crate::publish::publish;
use crate::state::AppState;
use crate::worktree_before::worktree_before;
use gicio_core::ai::{self, AccessMode};
use gicio_core::diff::Side;
use gicio_core::domain::{ChunkId, DiscussionId, FilePath, TreeId};
use gicio_core::review::{export_markdown, Author, Finding, FindingId, FindingStatus, HunkRef, Message, MessageKind, Snapshot, Discussion};
use serde::Deserialize;
use std::collections::HashSet;
use tauri::{AppHandle, Manager};

/// Hands every comment the AI has not answered yet to it as one task (like submitting a GitHub review).
#[tauri::command]
pub async fn answer_comments(app: AppHandle) -> Result<Snapshot, CommandError> {
    off_main(&app, start_answering).await
}

/// Marks the comments as being answered and starts the AI on them. Blocking.
fn start_answering(app: &AppHandle, state: &AppState) -> Result<Snapshot, CommandError> {
    let mut s = state.session()?;
    let waiting: Vec<&Discussion> = s.state.discussions.iter().filter(|t| t.awaits_answer()).collect();
    if waiting.is_empty() {
        return Err("no comments waiting for an answer".into());
    }
    let mode = if waiting.iter().any(|t| t.allow_edits) { AccessMode::Edit } else { AccessMode::ReadOnly };
    let discussions: Vec<DiscussionId> = waiting.iter().map(|t| t.id.clone()).collect();
    let prompt = ai::build_review_prompt(&s, &discussions, &state.settings.instructions());
    for t in s.state.discussions.iter_mut().filter(|t| discussions.contains(&t.id)) {
        t.busy = true;
    }
    s.touch();
    let snap = publish(app, &s);
    let (backend, repo) = (s.state.backend.clone(), s.state.repo.clone());
    drop(s);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let _turn = state.jobs.edit_lock.lock().await;
        let title = format!("Answer {} comment(s)", discussions.len());
        let before = if mode == AccessMode::Edit { worktree_before(&repo).await } else { None };
        let res = run_ai_job(&app, JobKind::Review, &title, &backend, &repo, &prompt, mode).await;
        let by = backend.label();
        let _ = off_main(&app, move |app, state| end_answering(app, state, &discussions, (&title, &by, before), res)).await;
    });
    Ok(snap)
}

/// Puts the AI's replies in their discussions and records what it changed, as `(title, by, before)`
/// says. Blocking.
fn end_answering(app: &AppHandle, state: &AppState, discussions: &[DiscussionId], (title, by, before): (&str, &str, Option<TreeId>), res: Result<String, CommandError>) -> Result<(), CommandError> {
    let mut s = state.session()?;
    let author = Author::Ai { backend: by.to_string() };
    match &res {
        Ok(answer) => match ai::parse_review_replies(answer) {
            Some(replies) => {
                for r in replies {
                    let _ = s.push_message(&DiscussionId::from_raw(r.discussion), Message::new(author.clone(), MessageKind::Text, r.reply.trim()));
                }
            }
            None => {
                let _ = s.push_message(&discussions[0], Message::new(author.clone(), MessageKind::Text, answer.trim()));
            }
        },
        Err(e) => {
            let _ = s.push_message(&discussions[0], Message::new(Author::System, MessageKind::Error, e.to_string()));
        }
    }
    let _ = s.refresh(Some((None, title.to_string(), Some(discussions[0].clone()))));
    if let Some(change) = s.record_change(before, title, by, Some(discussions[0].clone())) {
        let body = format!("Code changed in {}; added as a step at the end.", s.change_files(&change));
        let _ = s.push_message(&discussions[0], Message::new(Author::System, MessageKind::CodeChanged, body).with_change(Some(change)));
    }
    for t in s.state.discussions.iter_mut().filter(|t| discussions.contains(&t.id)) {
        t.busy = false;
    }
    s.touch();
    publish(app, &s);
    Ok(())
}

#[tauri::command]
pub async fn export_review(app: AppHandle) -> Result<String, CommandError> {
    off_main(&app, |_, state| Ok(export_markdown(&*state.session()?))).await
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ReviewScope {
    All,
    Chunk { id: ChunkId },
    File { path: FilePath },
    Lines { path: FilePath, side: Side, start: u32, end: u32 },
}

/// The AI reviews the whole change, one step, one file or selected lines and reports findings.
/// Returns the job doing it, so the UI can offer to run it again when it fails.
#[tauri::command]
pub async fn ai_review(app: AppHandle, scope: ReviewScope, focus: Option<String>) -> Result<JobId, CommandError> {
    off_main(&app, move |app, state| start_ai_review(app, state, scope, focus)).await
}

/// Adds the review's job and starts the AI on it. Blocking.
fn start_ai_review(app: &AppHandle, state: &AppState, scope: ReviewScope, focus: Option<String>) -> Result<JobId, CommandError> {
    let s = state.session()?;
    let (refs, title, focus): (Vec<HunkRef>, String, Option<String>) = match scope {
        ReviewScope::All => (s.files.iter().flat_map(|f| f.hunks.iter().map(HunkRef::of)).collect(), "AI review of the whole change".into(), focus),
        ReviewScope::Chunk { id } => {
            let c = s.chunk(&id).ok_or("no such step")?;
            (c.hunks.clone(), format!("AI review: {}", c.title), focus)
        }
        ReviewScope::File { path } => {
            let file = s.file(&path).ok_or("file not in the change")?;
            let refs = file.hunks.iter().map(HunkRef::of).collect();
            (refs, format!("AI review: {path}"), Some(focus.map(|f| format!("{f} (only {path})")).unwrap_or(format!("only {path}"))))
        }
        ReviewScope::Lines { path, side, start, end } => {
            let file = s.file(&path).ok_or("file not in the change")?;
            let refs = file
                .hunks
                .iter()
                .filter(|h| h.lines.iter().any(|l| matches!(if side == Side::Old { l.old_no } else { l.new_no }, Some(n) if n >= start && n <= end)))
                .map(HunkRef::of)
                .collect();
            let lines = format!("{path} lines {start}-{end}");
            (refs, format!("AI review: {lines}"), Some(focus.map(|f| format!("{f} ({lines})")).unwrap_or(format!("only {lines}"))))
        }
    };
    let skip = state.settings.skip_filter();
    let refs: Vec<HunkRef> = refs.into_iter().filter(|r| !skip.skips(&r.path)).collect();
    if refs.is_empty() {
        return Err("nothing to review (only lock or generated files, which are skipped in Settings)".into());
    }
    let paths: HashSet<FilePath> = refs.iter().map(|r| r.path.clone()).collect();
    let prompt = ai::build_ai_review_prompt(&s, &refs, focus.as_deref(), &state.settings.instructions());
    let (backend, repo) = (s.state.backend.clone(), s.state.repo.clone());
    drop(s);
    let job = state.jobs.add(app, JobKind::AiReview, title.clone(), None, JobStatus::Queued);
    let id = job.clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = run_added_ai_job(&app, &job, &backend, &repo, &prompt, AccessMode::ReadOnly).await;
        let _ = off_main(&app, move |app, state| end_ai_review(app, state, &title, &paths, res)).await;
    });
    Ok(id)
}

/// Records the findings of the review titled `title` of `paths`. Blocking.
fn end_ai_review(app: &AppHandle, state: &AppState, title: &str, paths: &HashSet<FilePath>, res: Result<String, CommandError>) -> Result<(), CommandError> {
    let mut s = state.session()?;
    let note = match res.as_deref().map(ai::parse_ai_review) {
        Ok(Some(review)) => format!("{title}: {} finding(s).", s.apply_ai_review(title, review, paths)),
        Ok(None) => format!("{title}: the AI did not return findings in the expected format."),
        Err(e) => format!("{title} failed: {e}"),
    };
    s.state.chat.push(Message::new(Author::System, MessageKind::Text, note));
    publish(app, &s);
    Ok(())
}

#[tauri::command]
pub async fn set_findings_status(app: AppHandle, ids: Vec<FindingId>, status: FindingStatus) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.set_finding_status(&ids, status);
        Ok(publish(app, &s))
    })
    .await
}

/// Applies the code the AI suggested for a finding; the reviewer chose it, so it counts as accepted.
#[tauri::command]
pub async fn apply_suggestion(app: AppHandle, id: FindingId, after: Option<ChunkId>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.apply_suggestion(&id, after).map_err(|e| format!("{e:#}"))?;
        Ok(publish(app, &s))
    })
    .await
}

/// The AI fixes the given findings in the background; changes land at the end of the queue.
#[tauri::command]
pub async fn fix_findings(app: AppHandle, ids: Vec<FindingId>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| start_fixing(app, state, ids)).await
}

/// Marks the findings as being fixed and starts the AI on them. Blocking.
fn start_fixing(app: &AppHandle, state: &AppState, ids: Vec<FindingId>) -> Result<Snapshot, CommandError> {
    let mut s = state.session()?;
    let findings = s.findings_by_id(&ids);
    if findings.is_empty() {
        return Err("no findings selected".into());
    }
    let prompt = ai::build_fix_prompt(&s, &findings, &state.settings.instructions());
    s.set_finding_status(&ids, FindingStatus::Fixing);
    let snap = publish(app, &s);
    let (backend, repo) = (s.state.backend.clone(), s.state.repo.clone());
    drop(s);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let _turn = state.jobs.edit_lock.lock().await;
        let title = fix_title(&findings);
        let before = worktree_before(&repo).await;
        let res = run_ai_job(&app, JobKind::Fix, &title, &backend, &repo, &prompt, AccessMode::Edit).await;
        let by = backend.label();
        let _ = off_main(&app, move |app, state| end_fixing(app, state, &ids, (&title, &by, before), res)).await;
    });
    Ok(snap)
}

fn fix_title(findings: &[Finding]) -> String {
    match findings {
        [one] => format!("Fix: {}", one.title),
        all => format!("Fix {} findings", all.len()),
    }
}

/// Records how fixing went and what the AI changed, as `(title, by, before)` says. Blocking.
fn end_fixing(app: &AppHandle, state: &AppState, ids: &[FindingId], (title, by, before): (&str, &str, Option<TreeId>), res: Result<String, CommandError>) -> Result<(), CommandError> {
    let mut s = state.session()?;
    s.set_finding_status(ids, if res.is_ok() { FindingStatus::Fixed } else { FindingStatus::Open });
    let body = match &res {
        Ok(a) => format!("**{title}**\n\n{}", a.trim()),
        Err(e) => format!("{title} failed: {e}"),
    };
    let _ = s.refresh(Some((None, title.to_string(), None)));
    let change = s.record_change(before, title, by, None);
    s.state.chat.push(Message::new(Author::Ai { backend: by.to_string() }, if res.is_ok() { MessageKind::Text } else { MessageKind::Error }, body).with_change(change));
    publish(app, &s);
    Ok(())
}
