use crate::publish::{err, publish};
use crate::state::AppState;
use gicio_core::domain::{CommitId, GitRef, RepoRoot, ThreadId};
use gicio_core::pull_request::{self, comments, PreparedPullRequest, PullRequestDirs, PullRequestUrl};
use gicio_core::review::Snapshot;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager, State};

/// Fetches a GitHub pull request or GitLab merge request and checks it out in its own review copy.
/// `candidates` are repositories the reviewer opened before: the first clone of the request's
/// project among them is fetched into, else gicio clones the project itself.
#[tauri::command]
pub async fn prepare_pull_request(app: AppHandle, url: String, candidates: Vec<PathBuf>) -> Result<PreparedPullRequest, String> {
    let url = PullRequestUrl::parse(&url).map_err(err)?;
    let data = app.path().app_data_dir().map_err(err)?;
    let dirs = PullRequestDirs { clones: data.join("clones"), worktrees: data.join("pull-requests") };
    tauri::async_runtime::spawn_blocking(move || pull_request::prepare(&url, &candidates, &dirs)).await.map_err(err)?.map_err(err)
}

fn head(repo: &RepoRoot) -> anyhow::Result<CommitId> {
    gicio_core::git::resolve_commit(repo, &GitRef::new("HEAD")?)
}

/// The request under review and its review copy.
fn under_review(state: &State<'_, AppState>) -> Result<(PullRequestUrl, RepoRoot), String> {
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
pub async fn sync_pull_request_comments(app: AppHandle, state: State<'_, AppState>) -> Result<CommentsSynced, String> {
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

/// Posts message `message` of `thread` to the request: as a reply when the thread is a discussion
/// there, else as a new comment on its lines (or on the whole request).
#[tauri::command]
pub async fn post_to_pull_request(app: AppHandle, state: State<'_, AppState>, thread: ThreadId, message: usize) -> Result<Snapshot, String> {
    let (pr, repo) = under_review(&state)?;
    let (target, body) = state.session()?.comment_target(&thread, message).map_err(err)?;
    let posted = tauri::async_runtime::spawn_blocking(move || comments::post(&pr, &target, &body, &head(&repo)?)).await.map_err(err)?.map_err(err)?;
    let mut s = state.session()?;
    s.mark_posted(&thread, message, posted).map_err(err)?;
    Ok(publish(&app, &s))
}
