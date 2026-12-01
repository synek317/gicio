use crate::command_error::CommandError;
use crate::jobs::run_tool_job;
use crate::off_main::off_main;
use crate::publish::publish;
use crate::state::AppState;
use crate::worktree_before::worktree_before;
use gicio_core::domain::RepoRoot;
use gicio_core::review::FindingSource;
use gicio_core::tools::{self, ToolDiagnostic};
use serde::Deserialize;
use std::future::Future;
use tauri::{AppHandle, State};

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    Fmt,
    Clippy,
    ClippyFix,
    DotnetFormat,
    DotnetBuild,
}

/// Runs a project tool, then re-reads the diff (and, for linters, records their findings).
#[tauri::command]
pub async fn run_tool(app: AppHandle, state: State<'_, AppState>, tool: Tool) -> Result<String, CommandError> {
    let repo = state.session()?.state.repo.clone();
    match tool {
        Tool::Clippy => lint(&app, "cargo clippy", FindingSource::Clippy, tools::cargo_clippy(&repo)).await,
        Tool::DotnetBuild => lint(&app, "dotnet build", FindingSource::Dotnet, tools::dotnet_build(&repo)).await,
        Tool::Fmt => fix(&app, &repo, "cargo fmt", "cargo fmt done", tools::cargo_fmt(&repo)).await,
        Tool::ClippyFix => fix(&app, &repo, "cargo clippy --fix", "clippy fixes applied", tools::cargo_clippy_fix(&repo)).await,
        Tool::DotnetFormat => fix(&app, &repo, "dotnet format", "dotnet format done", tools::dotnet_format(&repo)).await,
    }
}

/// A linter: its warnings in changed files become findings.
async fn lint(app: &AppHandle, title: &str, source: FindingSource, run: impl Future<Output = anyhow::Result<Vec<ToolDiagnostic>>>) -> Result<String, CommandError> {
    let diags = run_tool_job(app, title, run).await?;
    let n = off_main(app, move |app, state| {
        let mut s = state.session()?;
        let n = s.set_tool_findings(source, None, diags);
        publish(app, &s);
        Ok(n)
    })
    .await?;
    Ok(format!("{title}: {n} finding(s) in changed files, in To do and next to the code"))
}

/// A tool that edits code: records what it changes, to look at and keep or undo.
async fn fix(app: &AppHandle, repo: &RepoRoot, title: &str, report: &str, run: impl Future<Output = anyhow::Result<()>>) -> Result<String, CommandError> {
    let before = worktree_before(repo).await;
    run_tool_job(app, title, run).await?;
    let by = title.to_string();
    let changed = off_main(app, move |app, state| {
        let mut s = state.session()?;
        s.refresh(None).map_err(|e| e.to_string())?;
        let changed = s.record_change(before, &by, &by, None).is_some();
        publish(app, &s);
        Ok(changed)
    })
    .await?;
    Ok(if changed { format!("{report}; see its changes in To do") } else { format!("{report}; nothing changed") })
}
