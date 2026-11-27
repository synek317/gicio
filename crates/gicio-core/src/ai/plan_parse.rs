//! Reads the planner's answer: one JSON object per line, one line per review step, so steps can be
//! shown while the rest is still being written. The older single `{"features":[…]}` object is still read.

use super::json_extract::extract_object_with_key;
use super::plan_labels::parse_label;
use crate::diff::{Hunk, LineKind, Side};
use crate::review::{HunkPart, Note, PlannedChunk, PlannedItem};
use anyhow::{bail, Context, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct RawStep {
    #[serde(default)]
    feature: Option<String>,
    title: String,
    #[serde(default)]
    summary: String,
    hunks: Vec<String>,
    #[serde(default)]
    notes: Vec<RawNote>,
}

#[derive(Deserialize)]
struct RawNote {
    at: String,
    text: String,
}

#[derive(Deserialize)]
struct RawPlan {
    features: Vec<RawFeature>,
}

#[derive(Deserialize)]
struct RawFeature {
    title: String,
    chunks: Vec<RawStep>,
}

/// One line of the answer as a step; `None` for anything else (prose, code fences, a cut-off line).
pub fn parse_step_line(line: &str, hunks: &[Hunk]) -> Option<PlannedChunk> {
    let line = line.trim().trim_end_matches(',');
    if !line.starts_with('{') {
        return None;
    }
    to_step(serde_json::from_str(line).ok()?, None, hunks)
}

/// The whole answer as steps, in order.
pub fn parse_plan(answer: &str, hunks: &[Hunk]) -> Result<Vec<PlannedChunk>> {
    let mut steps: Vec<PlannedChunk> = answer.lines().filter_map(|l| parse_step_line(l, hunks)).collect();
    if steps.is_empty() {
        let value = extract_object_with_key(answer, "features").with_context(|| format!("planner returned no plan: {}", answer.chars().take(400).collect::<String>()))?;
        let raw: RawPlan = serde_json::from_value(value)?;
        steps = raw.features.into_iter().flat_map(|f| f.chunks.into_iter().map(move |c| (f.title.clone(), c))).filter_map(|(f, c)| to_step(c, Some(f), hunks)).collect();
    }
    if steps.is_empty() {
        bail!("planner returned an empty plan");
    }
    Ok(steps)
}

fn to_step(raw: RawStep, feature: Option<String>, hunks: &[Hunk]) -> Option<PlannedChunk> {
    let items: Vec<PlannedItem> = raw.hunks.iter().filter_map(|l| item(l, hunks)).collect();
    if items.is_empty() {
        return None;
    }
    Some(PlannedChunk {
        title: raw.title,
        summary: raw.summary,
        items,
        notes: raw.notes.iter().filter_map(|n| note(n, hunks)).collect(),
        group: raw.feature.or(feature).filter(|f| !f.trim().is_empty()),
    })
}

fn item(label: &str, hunks: &[Hunk]) -> Option<PlannedItem> {
    let label = parse_label(label)?;
    let h = hunks.get(label.hunk)?;
    let part = label.rows.and_then(|(a, b)| HunkPart::new(a as u32, b.min(h.lines.len()) as u32).ok());
    Some(PlannedItem { hunk: h.id.clone(), part })
}

fn note(n: &RawNote, hunks: &[Hunk]) -> Option<Note> {
    let label = parse_label(&n.at)?;
    let h = hunks.get(label.hunk)?;
    let line = h.lines.get(label.rows.map_or(0, |r| r.0))?;
    let (side, no) = match line.kind {
        LineKind::Removed => (Side::Old, line.old_no?),
        _ => (Side::New, line.new_no?),
    };
    Some(Note { path: h.path.clone(), side, line: no, text: n.text.clone(), code: line.text.clone(), outdated: false })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::DiffLine;
    use crate::domain::{FilePath, HunkId};

    fn hunks() -> Vec<Hunk> {
        (1..=2)
            .map(|n| Hunk {
                id: HunkId::from_content("a.rs", &n.to_string(), 0),
                path: FilePath::new("a.rs").unwrap(),
                old_start: n,
                old_len: 0,
                new_start: n,
                new_len: 2,
                lines: (1..=2).map(|i| DiffLine { kind: LineKind::Added, old_no: None, new_no: Some(i), text: format!("line {i}") }).collect(),
            })
            .collect()
    }

    #[test]
    fn reads_one_step_per_line_and_skips_the_rest() {
        let answer = "Here is the plan:\n```\n{\"feature\":\"Parser\",\"title\":\"Types\",\"summary\":\"s\",\"hunks\":[\"H1\"],\"notes\":[{\"at\":\"H1:2\",\"text\":\"why\"}]}\n{\"feature\":\"Parser\",\"title\":\"Logic\",\"hunks\":[\"H2:1-1\"]}\n```";
        let steps = parse_plan(answer, &hunks()).unwrap();
        assert_eq!(steps.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["Types", "Logic"]);
        assert_eq!(steps[0].group.as_deref(), Some("Parser"));
        assert_eq!(steps[0].notes[0].line, 2);
        assert!(steps[1].items[0].part.is_some());
    }

    #[test]
    fn a_cut_off_line_is_not_a_step() {
        assert!(parse_step_line("{\"title\":\"Types\",\"hunks\":[\"H1\"", &hunks()).is_none());
        assert!(parse_step_line("{\"title\":\"Nothing known\",\"hunks\":[\"H9\"]}", &hunks()).is_none());
    }

    #[test]
    fn still_reads_the_older_single_object() {
        let answer = r#"{"features":[{"title":"F","chunks":[{"title":"A","hunks":["H1","H2"]}]}]}"#;
        let steps = parse_plan(answer, &hunks()).unwrap();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].items.len(), 2);
        assert_eq!(steps[0].group.as_deref(), Some("F"));
    }
}
