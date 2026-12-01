//! What the working tree looked like before a job that may edit it, to show (and undo) what the job
//! changed.

use gicio_core::domain::{RepoRoot, TreeId};

/// Asks git off the window's thread. `None` when it cannot tell: the job's changes are then not
/// recorded as a change to keep or undo.
pub async fn worktree_before(repo: &RepoRoot) -> Option<TreeId> {
    let repo = repo.clone();
    tauri::async_runtime::spawn_blocking(move || gicio_core::git::worktree_tree(&repo).ok()).await.ok().flatten()
}
