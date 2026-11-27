use crate::publish::{err, publish};
use crate::jobs::{JobKind, JobStatus, Jobs};
use crate::state::AppState;
use gicio_core::ai::{self, PlanRequest, StepCount, StepSink};
use gicio_core::domain::HunkId;
use gicio_core::review::{split_mechanical, Chunk, PlanIds, PlannedChunk, PlannedItem, Session, Snapshot};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, State};

/// What planning starts from: the request for the AI, the steps kept, and the steps made without it.
struct PlanStart {
    req: PlanRequest,
    keep: Vec<Chunk>,
    /// Mechanical changes and skipped files, appended after what the AI plans.
    extra: Vec<PlannedChunk>,
}

fn begin(app: &AppHandle, state: &AppState, replan: bool, steps: StepCount) -> Result<PlanStart, String> {
    let mut s = state.session()?;
    if s.planning {
        return Err("planning is already running".into());
    }
    let (keep, wanted): (Vec<Chunk>, Option<HashSet<_>>) = if replan {
        let (keep, pending) = s.replan_split();
        (keep, Some(pending.into_iter().collect()))
    } else {
        (Vec::new(), None)
    };
    let skip = state.settings.skip_filter();
    let (skipped, hunks): (Vec<_>, Vec<_>) = s.files.iter().flat_map(|f| f.hunks.iter()).filter(|h| wanted.as_ref().is_none_or(|w| w.contains(&h.id))).cloned().partition(|h| skip.skips(&h.path));
    let skipped: Vec<HunkId> = skipped.into_iter().map(|h| h.id).collect();
    let (hunks, mechanical) = split_mechanical(hunks);
    let extra: Vec<PlannedChunk> = mechanical.into_iter().chain((!skipped.is_empty()).then(|| skipped_step(&skipped))).collect();
    // Kept steps and the steps made without the AI count towards a number of steps the reviewer named.
    let existing_steps = keep.len() + extra.len();
    let req = PlanRequest {
        backend: s.state.backend.clone(),
        repo: s.state.repo.clone(),
        base_ref: s.state.base_ref.clone(),
        base_commit: s.state.base_commit.clone(),
        hunks,
        kept_titles: keep.iter().map(|c| c.title.clone()).collect(),
        extra: state.settings.instructions(),
        steps: steps.clone(),
        existing_steps,
        intent: s.state.intent.clone(),
    };
    s.state.step_count = steps;
    s.planning = true;
    s.touch();
    publish(app, &s);
    Ok(PlanStart { req, keep, extra })
}

/// Lock files and generated code, which the AI does not see.
fn skipped_step(skipped: &[HunkId]) -> PlannedChunk {
    PlannedChunk {
        title: "Lock files and generated code".into(),
        summary: "Not sent to the AI (see Settings → AI → skip). Usually not worth a line-by-line review; skim and accept.".into(),
        items: skipped.iter().map(|id| PlannedItem { hunk: id.clone(), part: None }).collect(),
        notes: Vec::new(),
        group: None,
    }
}

async fn plan_and_apply(app: AppHandle, state: State<'_, AppState>, replan: bool, steps: StepCount) -> Result<Snapshot, String> {
    let PlanStart { req, keep, extra } = begin(&app, &state, replan, steps)?;
    let title = if replan { "Re-plan remaining steps" } else { "Plan review steps" };
    let job = state.jobs.add(&app, JobKind::Plan, title.into(), None, JobStatus::Running);
    let cancel = state.jobs.start(&app, &job);
    let progress = Arc::new(Mutex::new(Progress { steps: Vec::new(), ids: PlanIds::default() }));
    // Steps made without the AI and the files not planned yet are on screen right away.
    show(&app, &state, &keep, &extra, &mut progress.lock().unwrap(), None);
    let on_step: StepSink = {
        let (app, keep, extra, progress) = (app.clone(), keep.clone(), extra.clone(), progress.clone());
        Box::new(move |step| show(&app, &app.state::<AppState>(), &keep, &extra, &mut progress.lock().unwrap(), Some(step)))
    };
    let result = ai::plan(req, Jobs::sink(&app, &job), on_step, Some(cancel)).await;
    state.jobs.set_status(&app, &job, match &result {
        Ok(_) => JobStatus::Done,
        Err(e) if e.to_string().contains("stopped") => JobStatus::Cancelled,
        Err(_) => JobStatus::Failed,
    });
    let mut s = state.session()?;
    s.planning = false;
    let mut progress = progress.lock().unwrap();
    let keep = current(&s, &keep);
    match result {
        Ok(planned) => {
            s.apply_streamed_plan(keep, &planned, &extra, true, &mut progress.ids);
            Ok(publish(&app, &s))
        }
        Err(e) => {
            // What was planned before it stopped stays; the rest goes back to one step per file.
            let streamed = std::mem::take(&mut progress.steps);
            s.apply_streamed_plan(keep, &streamed, &extra, true, &mut progress.ids);
            publish(&app, &s);
            Err(err(e))
        }
    }
}

/// The steps planned so far, and the ids they got on screen.
struct Progress {
    steps: Vec<PlannedChunk>,
    ids: PlanIds,
}

/// Puts the plan so far on screen, with `step` added to it.
fn show(app: &AppHandle, state: &AppState, keep: &[Chunk], extra: &[PlannedChunk], progress: &mut Progress, step: Option<PlannedChunk>) {
    let Ok(mut s) = state.session() else { return };
    progress.steps.extend(step);
    let keep = current(&s, keep);
    s.apply_streamed_plan(keep, &progress.steps, extra, false, &mut progress.ids);
    publish(app, &s);
}

/// Steps kept during a re-plan may have changed meanwhile; their current version.
fn current(s: &Session, keep: &[Chunk]) -> Vec<Chunk> {
    keep.iter().filter_map(|k| s.chunk(&k.id).cloned()).collect()
}

#[tauri::command]
pub async fn plan_ai(app: AppHandle, state: State<'_, AppState>, steps: StepCount) -> Result<Snapshot, String> {
    plan_and_apply(app, state, false, steps).await
}

/// Re-plans only chunks the reviewer has not touched yet.
#[tauri::command]
pub async fn replan_ai(app: AppHandle, state: State<'_, AppState>, steps: StepCount) -> Result<Snapshot, String> {
    plan_and_apply(app, state, true, steps).await
}
