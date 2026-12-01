use crate::command_error::CommandError;
use crate::jobs::{run_ai_job, JobKind};
use crate::publish::{err, publish};
use gicio_core::ai::{self, AccessMode};
use crate::state::AppState;
use gicio_core::domain::{CommitId, DiscussionId, GitRef, RepoRoot};
use gicio_core::pull_request::{self, comments, hand_back, GicioHome, LegacyDirs, PreparedPullRequest, PullRequestDirs, PullRequestUrl};
use gicio_core::review::Snapshot;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

/// gicio's own directory, `~/.gicio`: clones, review copies and reviews of requests.
pub fn gicio_home(app: &AppHandle) -> Result<GicioHome, CommandError> {
    GicioHome::in_home(&app.path().home_dir().map_err(err)?).map_err(err)
}

/// Fetches a GitHub pull request or GitLab merge request and checks it out in its own review copy.
/// `candidates` are the repository on the start screen (the current directory when started from a
/// terminal) and the ones the reviewer opened before: the first clone of the request's project
/// among them is fetched into, else gicio clones the project itself.
#[tauri::command]
pub async fn prepare_pull_request(app: AppHandle, url: String, candidates: Vec<PathBuf>) -> Result<PreparedPullRequest, CommandError> {
    let url = PullRequestUrl::parse(&url).map_err(err)?;
    let legacy = app.path().app_data_dir().ok().map(LegacyDirs::new);
    let dirs = PullRequestDirs { home: gicio_home(&app)?, legacy };
    tauri::async_runtime::spawn_blocking(move || pull_request::prepare(&url, &candidates, &dirs)).await.map_err(err)?.map_err(err)
}

fn head(repo: &RepoRoot) -> anyhow::Result<CommitId> {
    gicio_core::git::resolve_commit(repo, &GitRef::new("HEAD")?)
}

/// The request under review and its review copy.
fn under_review(state: &State<'_, AppState>) -> Result<(PullRequestUrl, RepoRoot), CommandError> {
    let s = state.session()?;
    let pr = s.state.pull_request.as_ref().ok_or("this review is not of a pull or merge request")?;
    Ok((pr.url.clone(), s.state.repo.clone()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentsSynced {
    /// How many comments were new.
    added: usize,
    snapshot: Snapshot,
}

/// Reads the comments of the request under review into its discussions (only what is new).
#[tauri::command]
pub async fn sync_pull_request_comments(app: AppHandle, state: State<'_, AppState>) -> Result<CommentsSynced, CommandError> {
    let (pr, repo) = under_review(&state)?;
    let fetched_for = repo.clone();
    let discussions = tauri::async_runtime::spawn_blocking(move || comments::fetch(&pr, &head(&repo)?)).await.map_err(err)?.map_err(err)?;
    let mut s = state.session()?;
    if s.state.repo != fetched_for {
        return Err("another review was opened meanwhile".into());
    }
    let added = s.merge_remote(discussions);
    Ok(CommentsSynced { added, snapshot: publish(&app, &s) })
}

/// Posts message `message` of `discussion` to the request: as a reply when the discussion is a discussion
/// there, else as a new comment on its lines (or on the whole request).
#[tauri::command]
pub async fn post_to_pull_request(app: AppHandle, state: State<'_, AppState>, discussion: DiscussionId, message: usize) -> Result<Snapshot, CommandError> {
    let (pr, repo) = under_review(&state)?;
    let (target, body) = state.session()?.comment_target(&discussion, message).map_err(err)?;
    let posted = tauri::async_runtime::spawn_blocking(move || comments::post(&pr, &target, &body, &head(&repo)?)).await.map_err(err)?.map_err(err)?;
    let mut s = state.session()?;
    s.mark_posted(&discussion, message, posted).map_err(err)?;
    Ok(publish(&app, &s))
}

/// What wrapping up the request's review would involve: the changes in its review copy and the
/// request's branch.
#[tauri::command]
pub async fn pull_request_hand_back_info(state: State<'_, AppState>) -> Result<hand_back::HandBackInfo, CommandError> {
    let (pr, repo) = under_review(&state)?;
    tauri::async_runtime::spawn_blocking(move || hand_back::info(&repo, &pr)).await.map_err(err)?.map_err(err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HandedBack {
    #[serde(flatten)]
    result: hand_back::HandedBack,
    snapshot: Snapshot,
}

/// Does what the reviewer confirmed in the app: approves, posts suggestions, or opens a new
/// request with the review copy's changes.
#[tauri::command]
pub async fn hand_back_pull_request(app: AppHandle, state: State<'_, AppState>, plan: hand_back::HandBack) -> Result<HandedBack, CommandError> {
    let (pr, repo) = under_review(&state)?;
    let result = tauri::async_runtime::spawn_blocking(move || hand_back::run(&repo, &pr, &plan)).await.map_err(err)?.map_err(err)?;
    let s = state.session()?;
    Ok(HandedBack { result, snapshot: publish(&app, &s) })
}

/// A commit message for the review copy's changes, written by the AI.
#[tauri::command]
pub async fn suggest_review_commit_message(app: AppHandle, state: State<'_, AppState>) -> Result<String, CommandError> {
    let (prompt, backend, repo) = {
        let s = state.session()?;
        if s.state.pull_request.is_none() {
            return Err("this review is not of a pull or merge request".into());
        }
        let diff = hand_back::changes_diff(&s.state.repo).map_err(err)?;
        if diff.trim().is_empty() {
            return Err("the review copy has no changes".into());
        }
        (ai::build_commit_prompt(&s, &diff, &state.settings.instructions()), s.state.backend.clone(), s.state.repo.clone())
    };
    let msg = run_ai_job(&app, JobKind::Commit, "Commit message", &backend, &repo, &prompt, AccessMode::ReadOnly).await?;
    Ok(msg.trim().trim_matches('`').trim().to_string())
}
