//! The AI reviewer's verdict and the code it suggests, which the reviewer applies with one click.

use super::{AiConclusions, FindingId, FindingStatus, RefreshReport, Session};
use crate::ai::RawAiReview;
use crate::domain::{ChunkId, FilePath};
use anyhow::{bail, Context, Result};
use std::collections::HashSet;

impl Session {
    /// Takes in an AI review of `paths`: its findings replace the open AI ones there and its verdict,
    /// when it gave one, replaces the last one. Returns how many findings were added.
    pub fn apply_ai_review(&mut self, title: &str, review: RawAiReview, paths: &HashSet<FilePath>) -> usize {
        let n = self.add_ai_findings(review.findings, paths);
        let text = review.conclusions.trim();
        if !text.is_empty() {
            self.state.ai_conclusions = Some(AiConclusions { title: title.to_string(), text: text.to_string(), findings: n });
        }
        n
    }

    /// Writes the code a finding suggests over the lines it is about. The reviewer chose it, so like
    /// their own edit the lines it brings count as accepted.
    pub fn apply_suggestion(&mut self, id: &FindingId, after: Option<ChunkId>) -> Result<RefreshReport> {
        let f = self.state.findings.iter().find(|f| &f.id == id).context("no such finding")?.clone();
        let Some(suggestion) = f.suggestion.as_deref() else { bail!("this finding has no suggested code") };
        if f.status != FindingStatus::Open || f.outdated {
            bail!("the code this suggestion was for has changed since; ask the AI again");
        }
        let abs = self.state.repo.join(&f.path);
        let text = std::fs::read_to_string(&abs).with_context(|| format!("cannot read {}", f.path))?;
        let next = replace_lines(&text, f.line, f.end_line, &f.code, suggestion)?;
        let report = self.save_user_edit(&f.path, &next, after)?;
        self.set_finding_status(std::slice::from_ref(id), FindingStatus::Fixed);
        self.save()?;
        Ok(report)
    }
}

/// `text` with lines `start..=end` (counted from 1), which must still read `expected`, replaced by
/// `with` (no lines at all when it is empty). Keeps the file's line endings.
fn replace_lines(text: &str, start: u32, end: u32, expected: &str, with: &str) -> Result<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let (from, to) = (start.max(1) as usize - 1, end.max(start) as usize);
    if to > lines.len() || (to == lines.len() && text.ends_with('\n')) {
        bail!("the file is shorter than the suggestion expects; ask the AI again");
    }
    let region: Vec<&str> = lines[from..to].iter().map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    if region.join("\n") != expected {
        bail!("the code this suggestion was for has changed since; ask the AI again");
    }
    let eol = if lines[from].ends_with('\r') { "\r" } else { "" };
    let with = with.replace("\r\n", "\n");
    let with = with.strip_suffix('\n').unwrap_or(&with);
    let new: Vec<String> = if with.is_empty() { Vec::new() } else { with.split('\n').map(|l| format!("{l}{eol}")).collect() };
    let mut out: Vec<String> = lines[..from].iter().map(|l| l.to_string()).collect();
    out.extend(new);
    out.extend(lines[to..].iter().map(|l| l.to_string()));
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{parse_ai_review, AiBackend};
    use crate::diff::Side;
    use crate::domain::GitRef;
    use crate::review::{LineKey, MarkStatus};
    use crate::stage::StageMode;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[test]
    fn replaces_the_lines_and_keeps_the_rest() {
        assert_eq!(replace_lines("a\nb\nc\n", 2, 2, "b", "x\ny").unwrap(), "a\nx\ny\nc\n");
        assert_eq!(replace_lines("a\nb\nc", 3, 3, "c", "z\n").unwrap(), "a\nb\nz");
    }

    #[test]
    fn an_empty_suggestion_deletes_the_lines() {
        assert_eq!(replace_lines("a\nb\nc\n", 1, 2, "a\nb", "").unwrap(), "c\n");
    }

    #[test]
    fn follows_crlf_files() {
        assert_eq!(replace_lines("a\r\nb\r\n", 2, 2, "b", "x\ny").unwrap(), "a\r\nx\r\ny\r\n");
    }

    #[test]
    fn refuses_code_that_changed_or_lines_past_the_end() {
        assert!(replace_lines("a\nb\n", 2, 2, "old", "x").is_err());
        assert!(replace_lines("a\nb\n", 3, 3, "", "x").is_err());
    }

    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git").current_dir(dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
    }

    fn repo(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gicio-test-suggest-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q"]);
        git(&dir, &["config", "user.email", "t@t"]);
        git(&dir, &["config", "user.name", "t"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", "base"]);
        git(&dir, &["tag", "base"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\nfn login() { todo!() }\n").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-qm", "Add login"]);
        dir
    }

    const ANSWER: &str = r#"{"conclusions":"- Not ready: login panics","findings":[{"path":"a.rs","line":2,"severity":"error","title":"Panics","suggestion":"fn login() {}"}]}"#;

    #[test]
    fn a_review_leaves_its_verdict_and_a_suggestion_applied_counts_as_accepted() {
        let dir = repo("apply");
        let mut s = Session::open(&dir, GitRef::new("base").unwrap(), AiBackend::default(), StageMode::Memory).unwrap();
        let paths = HashSet::from([FilePath::new("a.rs").unwrap()]);
        assert_eq!(s.apply_ai_review("AI review of the whole change", parse_ai_review(ANSWER).unwrap(), &paths), 1);
        assert_eq!(s.state.ai_conclusions.as_ref().unwrap().text, "- Not ready: login panics");

        let id = s.state.findings[0].id.clone();
        s.apply_suggestion(&id, None).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("a.rs")).unwrap(), "fn a() {}\nfn login() {}\n");
        assert_eq!(s.state.findings[0].status, FindingStatus::Fixed);
        let key = LineKey { path: FilePath::new("a.rs").unwrap(), side: Side::New, line: 2 };
        assert_eq!(s.state.marks.status(&key), Some(MarkStatus::Accepted));
        assert!(s.apply_suggestion(&id, None).is_err(), "only once");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
