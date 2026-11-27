use super::plan_parse::{parse_plan, parse_step_line};
use super::plan_prompt::{build_plan_prompt, PlanPromptInput};
use super::{run_with_text, AccessMode, AiBackend, ExtraInstructions, LogSink, StepCount, TextSink};
use crate::diff::Hunk;
use crate::domain::{CommitId, GitRef, RepoRoot};
use crate::review::{Intent, PlannedChunk};
use anyhow::Result;
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;

pub struct PlanRequest {
    pub backend: AiBackend,
    pub repo: RepoRoot,
    pub base_ref: GitRef,
    pub base_commit: CommitId,
    pub hunks: Vec<Hunk>,
    pub kept_titles: Vec<String>,
    pub extra: ExtraInstructions,
    pub steps: StepCount,
    /// Steps that stay outside this plan (kept while re-planning, or made without the AI).
    pub existing_steps: usize,
    pub intent: Option<Intent>,
}

/// Receives each planned step as soon as the AI has written it.
pub type StepSink = Box<dyn Fn(PlannedChunk) + Send + Sync>;

/// Plans the review steps. `on_step` gets them one by one while the AI writes the plan (where the CLI
/// reports its answer as it goes); the return value is the whole plan.
pub async fn plan(req: PlanRequest, log: LogSink, on_step: StepSink, cancel: Option<oneshot::Receiver<()>>) -> Result<Vec<PlannedChunk>> {
    if req.hunks.is_empty() {
        return Ok(Vec::new());
    }
    let prompt = build_plan_prompt(&PlanPromptInput {
        repo: &req.repo,
        base_ref: &req.base_ref,
        base_commit: &req.base_commit,
        language: req.backend.language(),
        engine: &req.backend.engine,
        extra: &req.extra,
        hunks: &req.hunks,
        kept_titles: &req.kept_titles,
        steps: &req.steps,
        existing_steps: req.existing_steps,
        intent: req.intent.as_ref(),
    });
    let answer = run_with_text(&req.backend, &req.repo, &prompt, AccessMode::ReadOnly, log, Some(step_reader(Arc::new(req.hunks.clone()), on_step)), cancel).await?;
    parse_plan(&answer, &req.hunks)
}

/// Collects the answer into lines and hands each finished step line on.
fn step_reader(hunks: Arc<Vec<Hunk>>, on_step: StepSink) -> TextSink {
    let pending = Mutex::new(String::new());
    Box::new(move |text| {
        let mut buf = pending.lock().unwrap();
        buf.push_str(text);
        while let Some(end) = buf.find('\n') {
            let line: String = buf.drain(..=end).collect();
            if let Some(step) = parse_step_line(&line, &hunks) {
                on_step(step);
            }
        }
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::ai::{Engine, ShellCommand};
    use crate::diff::{DiffLine, LineKind};
    use crate::domain::{FilePath, HunkId};
    use std::time::{Duration, Instant};

    #[tokio::test]
    async fn steps_arrive_while_the_ai_is_still_writing() {
        let hunk = |n: u32| Hunk {
            id: HunkId::from_content("a.rs", &n.to_string(), 0),
            path: FilePath::new("a.rs").unwrap(),
            old_start: n,
            old_len: 0,
            new_start: n,
            new_len: 1,
            lines: vec![DiffLine { kind: LineKind::Added, old_no: None, new_no: Some(n), text: format!("line {n}") }],
        };
        // Reads the prompt, writes the first step, thinks a while, then writes the second.
        let script = r#"cat >/dev/null; echo '{"feature":"F","title":"One","hunks":["H1"]}'; sleep 1; echo '{"feature":"F","title":"Two","hunks":["H2"]}'"#;
        let req = PlanRequest {
            backend: AiBackend { engine: Engine::Custom { command: ShellCommand::new(script).unwrap() }, ..AiBackend::default() },
            repo: RepoRoot::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()).unwrap(),
            base_ref: GitRef::new("HEAD").unwrap(),
            base_commit: CommitId::new(&"0".repeat(40)).unwrap(),
            hunks: vec![hunk(1), hunk(2)],
            kept_titles: Vec::new(),
            extra: ExtraInstructions::default(),
            steps: StepCount::default(),
            existing_steps: 0,
            intent: None,
        };
        let start = Instant::now();
        let seen: Arc<Mutex<Vec<(String, Duration)>>> = Arc::default();
        let sink = seen.clone();
        let planned = plan(req, Box::new(|_| {}), Box::new(move |s| sink.lock().unwrap().push((s.title, start.elapsed()))), None).await.unwrap();
        let seen = seen.lock().unwrap();
        assert_eq!(planned.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["One", "Two"]);
        assert_eq!(seen.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(), ["One", "Two"]);
        assert!(seen[1].1 - seen[0].1 >= Duration::from_millis(700), "the first step came only at the end: {seen:?}");
    }
}
