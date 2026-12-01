use crate::command_error::CommandError;
use super::{JobId, JobKind, JobStatus, Jobs};
use crate::publish::err;
use crate::state::AppState;
use gicio_core::ai::{self, AccessMode, AiBackend};
use gicio_core::domain::RepoRoot;
use tauri::{AppHandle, Manager};

/// One AI call tracked in the activity panel (live log, Stop). Returns the final message.
pub async fn run_ai_job(app: &AppHandle, kind: JobKind, title: &str, backend: &AiBackend, repo: &RepoRoot, prompt: &str, mode: AccessMode) -> Result<String, CommandError> {
    let job = app.state::<AppState>().jobs.add(app, kind, title.to_string(), None, JobStatus::Running);
    run_added_ai_job(app, &job, backend, repo, prompt, mode).await
}

/// Like [`run_ai_job`], for a job already in the activity panel (whose id the UI was given).
pub async fn run_added_ai_job(app: &AppHandle, job: &JobId, backend: &AiBackend, repo: &RepoRoot, prompt: &str, mode: AccessMode) -> Result<String, CommandError> {
    let jobs = &app.state::<AppState>().jobs;
    let cancel = jobs.start(app, job);
    let res = ai::run_streaming(backend, repo, prompt, mode, Jobs::sink(app, job), Some(cancel)).await.map_err(err);
    jobs.finish(app, job, &res);
    res
}

/// A non-AI job (cargo fmt, clippy…) shown in the activity panel.
pub async fn run_tool_job<T>(app: &AppHandle, title: &str, fut: impl std::future::Future<Output = anyhow::Result<T>>) -> Result<T, CommandError> {
    let jobs = &app.state::<AppState>().jobs;
    let job = jobs.add(app, JobKind::Tool, title.to_string(), None, JobStatus::Running);
    let res = fut.await.map_err(err);
    jobs.finish(app, &job, &res);
    res
}

/// A command of the reviewer's (a test run) as a job: it prints as it goes and the reviewer can
/// stop it. `run` gets where to send each line and the future that fires on Stop.
pub async fn run_command_job<T, F>(app: &AppHandle, title: &str, run: impl FnOnce(Box<dyn Fn(&str) + Send + Sync>, Stop) -> F) -> Result<T, CommandError>
where
    F: std::future::Future<Output = anyhow::Result<T>>,
{
    let jobs = &app.state::<AppState>().jobs;
    let job = jobs.add(app, JobKind::Command, title.to_string(), None, JobStatus::Running);
    let stop = jobs.start(app, &job);
    let sink = Jobs::sink(app, &job);
    let res = run(Box::new(move |line| sink(line.to_string())), stopped(stop)).await.map_err(err);
    jobs.finish(app, &job, &res);
    res
}

/// Fires when the reviewer stops a job.
pub type Stop = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>;

/// Only a Stop counts: the job's end dropping the sender does not.
fn stopped(rx: tokio::sync::oneshot::Receiver<()>) -> Stop {
    Box::pin(async move {
        if rx.await.is_err() {
            std::future::pending::<()>().await;
        }
    })
}

pub fn status_of<T>(res: &Result<T, CommandError>) -> JobStatus {
    match res {
        Ok(_) => JobStatus::Done,
        Err(e) if e.is_stop() => JobStatus::Cancelled,
        Err(_) => JobStatus::Failed,
    }
}
