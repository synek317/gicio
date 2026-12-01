use crate::command_error::CommandError;
use crate::jobs::run_command_job;
use crate::off_main::off_main;
use crate::publish::publish;
use crate::state::AppState;
use anyhow::anyhow;
use gicio_core::domain::FilePath;
use gicio_core::review::FindingSource;
use gicio_core::tools::{self, CommandName, CommandRun};
use serde::Serialize;
use std::collections::HashSet;
use tauri::{AppHandle, Manager};

/// How a command of the reviewer's went, for the notice.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandReport {
    message: String,
    passed: bool,
}

/// Runs one of the reviewer's commands (settings, Commands) in the repository's root as a job they
/// can follow and stop. What its output locates in changed files replaces the command's earlier
/// findings. A failure that points at no changed file is an error with the end of the output.
#[tauri::command]
pub async fn run_project_command(app: AppHandle, name: String) -> Result<CommandReport, CommandError> {
    let name = CommandName::new(&name)?;
    let command = app.state::<AppState>().settings.command(&name).ok_or_else(|| anyhow!("there is no command named “{name}” in the settings"))?;
    let (repo, changed) = off_main(&app, |_, state| {
        let s = state.session()?;
        Ok((s.state.repo.clone(), s.files.iter().map(|f| f.path.clone()).collect::<HashSet<FilePath>>()))
    })
    .await?;
    let run = run_command_job(&app, name.as_str(), |log, stop| async move { tools::run_project_command(&repo, &command, &changed, log, stop).await }).await?;
    let CommandRun { found, outside, failure } = run;
    let kept = name.clone();
    let n = off_main(&app, move |app, state| {
        let mut s = state.session()?;
        let n = s.set_tool_findings(FindingSource::Command, Some(&kept), found);
        publish(app, &s);
        Ok(n)
    })
    .await?;
    let elsewhere = if outside > 0 { format!("; its output also points at {outside} place(s) outside the change") } else { String::new() };
    match failure {
        None if n == 0 => Ok(CommandReport { message: format!("{name} passed"), passed: true }),
        None => Ok(CommandReport { message: format!("{name} passed, with {n} finding(s) in changed files: in To do and next to the code"), passed: true }),
        Some(_) if n > 0 => Ok(CommandReport { message: format!("{name} failed: {n} finding(s) in changed files, in To do and next to the code{elsewhere}"), passed: false }),
        Some(f) => {
            let why = if outside > 0 { "its output points only at files outside the change" } else { "nothing in its output points at a file and line" };
            Err(anyhow::Error::new(f).context(format!("{name} failed; {why}")).into())
        }
    }
}
