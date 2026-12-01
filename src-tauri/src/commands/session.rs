use crate::command_error::CommandError;
use crate::commands::lsp::start_lsp;
use anyhow::Context;
use crate::commands::kept::{review_file, ReviewTarget};
use crate::commands::pull_request::gicio_home;
use crate::off_main::{blocking, off_main};
use crate::publish::{err, publish};
use crate::reread::reread_diff;
use crate::state::AppState;
use gicio_core::ai::AiBackend;
use gicio_core::diff::{self, FileTexts};
use gicio_core::domain::{ChangeIntent, ChunkId, FilePath, GitRef};
use gicio_core::pull_request::PullRequestInfo;
use gicio_core::review::{FileSplit, Session, Snapshot};
use gicio_core::stage::StageMode;
use gicio_core::stored::{self, KeptName};
use std::path::PathBuf;
use tauri::{AppHandle, State};

const MAX_PEEK_BYTES: u64 = 4 * 1024 * 1024;

/// `resume`: the kept review to continue (see `kept_reviews`); without it the current one is, unless
/// `fresh`.
#[tauri::command]
pub async fn open_session(app: AppHandle, state: State<'_, AppState>, repo: PathBuf, base: GitRef, backend: AiBackend, stage_mode: StageMode, intent: Option<ChangeIntent>, fresh: bool, pull_request: Option<PullRequestInfo>, resume: Option<KeptName>) -> Result<Snapshot, CommandError> {
    // A request's review belongs to the request, whichever clone its review copy was made from.
    let file = match &pull_request {
        Some(pr) => Some(gicio_home(&app)?.progress(&pr.url).map_err(err)?),
        None => None,
    };
    if let Some(name) = resume {
        let target = match &pull_request {
            Some(pr) => ReviewTarget::Request { url: pr.url.clone() },
            None => ReviewTarget::Repository { repo: repo.clone(), base: base.clone() },
        };
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || stored::continue_kept(&review_file(&app, &target)?, &name).map_err(err)).await.map_err(err)??;
    }
    let session = tauri::async_runtime::spawn_blocking(move || {
        let open = if fresh { Session::open_fresh_stored } else { Session::open_stored };
        let mut session = open(&repo, base, backend, stage_mode, file)?;
        // Without a new description the review keeps the one it has.
        if intent.is_some() {
            session.set_intent(intent)?;
        }
        // Opened again from the request's URL: its title may have changed. Otherwise it stays.
        if pull_request.is_some() {
            session.state.pull_request = pull_request;
            session.save()?;
        }
        anyhow::Ok(session)
    })
    .await
    .map_err(err)?
    .map_err(err)?;
    let root = session.state.repo.clone();
    let base = session.state.base_commit.clone();
    let snap = publish(&app, &session);
    state.replace_session(session);
    start_lsp(app.clone(), root.clone());
    crate::watch::watch_worktree(app.clone(), root, base);
    Ok(snap)
}

#[tauri::command]
pub async fn get_session(app: AppHandle) -> Result<Snapshot, CommandError> {
    off_main(&app, |_, state| Ok(state.session()?.snapshot())).await
}

#[tauri::command]
pub async fn refresh(app: AppHandle) -> Result<Snapshot, CommandError> {
    off_main(&app, |app, state| {
        let (s, _) = reread_diff(state)?;
        Ok(publish(app, &s))
    })
    .await
}

#[tauri::command]
pub async fn list_refs(repo: PathBuf) -> Result<Vec<String>, CommandError> {
    blocking(move || {
        let root = gicio_core::git::toplevel(&repo).map_err(err)?;
        gicio_core::git::list_refs(&root).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn file_texts(app: AppHandle, path: FilePath) -> Result<FileTexts, CommandError> {
    let (repo, base, (path, old_path, status)) = off_main(&app, move |_, state| {
        let s = state.session()?;
        let file = s.file(&path).ok_or("file is not part of the change")?;
        Ok((s.state.repo.clone(), s.state.base_commit.clone(), (file.path.clone(), file.old_path.clone(), file.status)))
    })
    .await?;
    // Read after letting go of the review: git need not keep anyone waiting.
    blocking(move || diff::file_texts(&repo, &base, &path, old_path.as_ref(), status).map_err(err)).await
}

/// Read-only peek at any file (definition targets may live in std or dependencies).
#[tauri::command]
pub async fn read_file(abs_path: PathBuf) -> Result<String, CommandError> {
    blocking(move || {
        let meta = std::fs::metadata(&abs_path).with_context(|| format!("cannot read {}", abs_path.display()))?;
        if meta.len() > MAX_PEEK_BYTES {
            return Err("file too large to preview".into());
        }
        Ok(std::fs::read_to_string(&abs_path).with_context(|| format!("cannot read {}", abs_path.display()))?)
    })
    .await
}

/// Discards all review progress for this base and starts with a file-by-file queue.
#[tauri::command]
pub async fn reset_review(app: AppHandle) -> Result<Snapshot, CommandError> {
    off_main(&app, |app, state| {
        let mut s = state.session()?;
        s.reset();
        Ok(publish(app, &s))
    })
    .await
}

/// Saves the reviewer's own edit of a working-tree file.
#[tauri::command]
pub async fn save_file(app: AppHandle, path: FilePath, text: String, after: Option<ChunkId>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.save_user_edit(&path, &text, after).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

#[tauri::command]
pub async fn set_diff_options(app: AppHandle, options: gicio_core::diff::DiffOptions) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.set_diff_options(options).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

/// Writes an exported file the user picked in a save dialog.
#[tauri::command]
pub async fn write_text_file(path: PathBuf, text: String) -> Result<(), CommandError> {
    blocking(move || Ok(std::fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))?)).await
}

#[tauri::command]
pub async fn set_stage_mode(app: AppHandle, mode: StageMode) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.set_stage_mode(mode).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

/// Review file by file (or by directory or library) instead of in AI-planned steps.
#[tauri::command]
pub async fn plan_by_files(app: AppHandle, split: FileSplit) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.plan_by_files(split);
        Ok(publish(app, &s))
    })
    .await
}

/// Remembers the step the reviewer is on, to return there next time.
#[tauri::command]
pub async fn set_last_chunk(app: AppHandle, chunk: Option<ChunkId>) -> Result<(), CommandError> {
    off_main(&app, move |_, state| {
        state.session()?.set_last_chunk(chunk);
        Ok(())
    })
    .await
}
