use crate::command_error::CommandError;
use crate::jobs::{run_ai_job, JobKind};
use crate::off_main::off_main;
use crate::publish::{err, publish};
use crate::state::AppState;
use crate::worktree_before::worktree_before;
use gicio_core::ai::{self, AccessMode};
use gicio_core::domain::{ChangeIntent, GitRef, RepoRoot, TreeId};
use gicio_core::review::{Author, Intent, Message, MessageKind, Requirement, RequirementId, RequirementStatus, Snapshot};
use tauri::{AppHandle, Manager};

const CHECK_TITLE: &str = "Check the change against the task";

/// The reviewer's description of the task; `None` goes back to the commit messages, if any.
#[tauri::command]
pub async fn set_intent(app: AppHandle, intent: Option<ChangeIntent>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.set_intent(intent).map_err(err)?;
        Ok(publish(app, &s))
    })
    .await
}

/// The AI compares the change with the task in the background. The result stays out if the review
/// or its task is no longer the one that was checked by then.
#[tauri::command]
pub async fn check_intent(app: AppHandle) -> Result<Snapshot, CommandError> {
    off_main(&app, start_intent_check).await
}

/// Marks the check as running and starts the AI on it. Blocking.
fn start_intent_check(app: &AppHandle, state: &AppState) -> Result<Snapshot, CommandError> {
    let mut s = state.session()?;
    if s.checking_intent {
        return Err("the change is already being checked".into());
    }
    let intent = s.state.intent.clone().ok_or("describe what the change was supposed to do first")?;
    if s.files.is_empty() {
        return Err("there is no change to check".into());
    }
    let prompt = ai::build_intent_check_prompt(&s, &state.settings.skip_filter(), &state.settings.instructions());
    let signature = gicio_core::review::line_signature(&s.files);
    s.checking_intent = true;
    s.intent_error = None;
    s.touch();
    let snap = publish(app, &s);
    let (backend, repo, base) = (s.state.backend.clone(), s.state.repo.clone(), s.state.base_ref.clone());
    drop(s);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = run_ai_job(&app, JobKind::IntentCheck, CHECK_TITLE, &backend, &repo, &prompt, AccessMode::ReadOnly).await;
        let _ = off_main(&app, move |app, state| end_intent_check(app, state, (&repo, &base, &intent), signature, res)).await;
    });
    Ok(snap)
}

/// Records what the check found, unless the review (`repo`, `base`) or its task changed meanwhile.
/// Blocking.
fn end_intent_check(app: &AppHandle, state: &AppState, (repo, base, intent): (&RepoRoot, &GitRef, &Intent), signature: Vec<u64>, res: Result<String, CommandError>) -> Result<(), CommandError> {
    let mut s = state.session()?;
    if &s.state.repo != repo || &s.state.base_ref != base {
        return Ok(());
    }
    s.checking_intent = false;
    s.touch();
    match res.as_deref().map(ai::parse_intent_check) {
        Ok(Some(_)) if s.state.intent.as_ref() != Some(intent) => s.intent_error = Some("The task changed during the check, so its result was dropped. Check again.".into()),
        Ok(Some(raw)) => {
            let found = s.apply_intent_check(raw, signature);
            let note = format!("{CHECK_TITLE}: {} requirement(s), {} change(s) beyond the task.", found.requirements, found.out_of_scope);
            s.state.chat.push(Message::new(Author::System, MessageKind::Text, note));
        }
        Ok(None) => s.intent_error = Some("The AI did not answer in the expected format. See its log in the activity panel.".into()),
        Err(e) => s.intent_error = Some(format!("The check failed: {e}")),
    }
    publish(app, &s);
    Ok(())
}

#[tauri::command]
pub async fn set_requirement_status(app: AppHandle, ids: Vec<RequirementId>, status: RequirementStatus) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| {
        let mut s = state.session()?;
        s.set_requirement_status(&ids, status);
        Ok(publish(app, &s))
    })
    .await
}

/// The AI finishes the given requirements in the background; its changes land at the end of the queue.
#[tauri::command]
pub async fn implement_requirements(app: AppHandle, ids: Vec<RequirementId>) -> Result<Snapshot, CommandError> {
    off_main(&app, move |app, state| start_implementing(app, state, ids)).await
}

/// Marks the requirements as being implemented and starts the AI on them. Blocking.
fn start_implementing(app: &AppHandle, state: &AppState, ids: Vec<RequirementId>) -> Result<Snapshot, CommandError> {
    let mut s = state.session()?;
    let requirements = s.requirements_by_id(&ids);
    if requirements.is_empty() {
        return Err("no requirements selected".into());
    }
    let prompt = ai::build_implement_prompt(&s, &requirements, &state.settings.instructions());
    s.set_requirement_status(&ids, RequirementStatus::Implementing);
    let snap = publish(app, &s);
    let (backend, repo) = (s.state.backend.clone(), s.state.repo.clone());
    drop(s);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let _turn = state.jobs.edit_lock.lock().await;
        let title = implement_title(&requirements);
        let before = worktree_before(&repo).await;
        let res = run_ai_job(&app, JobKind::Fix, &title, &backend, &repo, &prompt, AccessMode::Edit).await;
        let by = backend.label();
        let _ = off_main(&app, move |app, state| end_implementing(app, state, &repo, &ids, (&title, &by, before), res)).await;
    });
    Ok(snap)
}

fn implement_title(requirements: &[Requirement]) -> String {
    match requirements {
        [one] => format!("Implement: {}", one.text.chars().take(60).collect::<String>()),
        all => format!("Implement {} requirements", all.len()),
    }
}

/// Records how implementing went and what the AI changed, as `(title, by, before)` says. Blocking.
fn end_implementing(app: &AppHandle, state: &AppState, repo: &RepoRoot, ids: &[RequirementId], (title, by, before): (&str, &str, Option<TreeId>), res: Result<String, CommandError>) -> Result<(), CommandError> {
    let mut s = state.session()?;
    if &s.state.repo != repo {
        return Ok(());
    }
    s.set_requirement_status(ids, if res.is_ok() { RequirementStatus::Implemented } else { RequirementStatus::Open });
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
