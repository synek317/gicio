//! The journal itself: the latest runs, kept in memory for the app's lifetime.

use super::lines::cut;
use super::{ActivityEntry, ActivityEvent, ActivityId, ActivityKind, CommandLine, Outcome, UnixMillis};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

const MAX_ENTRIES: usize = 300;
const MAX_LINES: usize = 500;

type Listener = Arc<dyn Fn(&ActivityEvent) + Send + Sync>;

struct Journal {
    next: u64,
    entries: VecDeque<ActivityEntry>,
    listener: Option<Listener>,
}

static JOURNAL: Mutex<Journal> = Mutex::new(Journal { next: 1, entries: VecDeque::new(), listener: None });

fn lock() -> MutexGuard<'static, Journal> {
    JOURNAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Changes `f` makes are told to the listener, outside the lock.
fn change<R>(f: impl FnOnce(&mut Journal) -> (R, Option<ActivityEvent>)) -> R {
    let (r, event, listener) = {
        let mut j = lock();
        let (r, event) = f(&mut j);
        let listener = j.listener.clone();
        (r, event, listener)
    };
    if let (Some(event), Some(listener)) = (event, listener) {
        listener(&event);
    }
    r
}

/// Calls `listener` with every later change.
pub fn subscribe(listener: impl Fn(&ActivityEvent) + Send + Sync + 'static) {
    lock().listener = Some(Arc::new(listener));
}

/// The kept runs, oldest first.
pub fn entries() -> Vec<ActivityEntry> {
    lock().entries.iter().cloned().collect()
}

/// Forgets the runs that ended; returns what is left (the runs still going).
pub fn clear() -> Vec<ActivityEntry> {
    let mut j = lock();
    j.entries.retain(|e| e.outcome == Outcome::Running);
    j.entries.iter().cloned().collect()
}

fn entry_event(e: &ActivityEntry) -> ActivityEvent {
    ActivityEvent::Entry { entry: ActivityEntry { output: Vec::new(), ..e.clone() } }
}

fn add(j: &mut Journal, entry: ActivityEntry) {
    if j.entries.len() >= MAX_ENTRIES {
        let oldest_ended = j.entries.iter().position(|e| e.outcome != Outcome::Running).unwrap_or(0);
        j.entries.remove(oldest_ended);
    }
    j.entries.push_back(entry);
}

fn new_entry(j: &mut Journal, kind: ActivityKind, command: CommandLine, dir: Option<PathBuf>, started: UnixMillis) -> ActivityEntry {
    let id = ActivityId::new(j.next);
    j.next += 1;
    ActivityEntry { id, kind, command, dir, started, ended: None, outcome: Outcome::Running, output: Vec::new(), omitted_lines: 0 }
}

pub(super) fn begin(kind: ActivityKind, command: CommandLine, dir: Option<PathBuf>) -> ActivityId {
    change(|j| {
        let entry = new_entry(j, kind, command, dir, UnixMillis::now());
        let (id, event) = (entry.id, entry_event(&entry));
        add(j, entry);
        (id, Some(event))
    })
}

pub(super) fn append(id: ActivityId, line: &str) {
    change(|j| {
        let Some(e) = j.entries.iter_mut().find(|e| e.id == id) else { return ((), None) };
        if e.output.len() >= MAX_LINES {
            e.output.remove(0);
            e.omitted_lines += 1;
        }
        let line = cut(line);
        e.output.push(line.clone());
        ((), Some(ActivityEvent::Output { id, line }))
    })
}

pub(super) fn end(id: ActivityId, outcome: Outcome) {
    change(|j| {
        let Some(e) = j.entries.iter_mut().find(|e| e.id == id) else { return ((), None) };
        e.ended = Some(UnixMillis::now());
        e.outcome = outcome;
        ((), Some(entry_event(e)))
    })
}

/// A run that already ended, `took_ms` long, with its output.
pub(super) fn record(kind: ActivityKind, command: CommandLine, dir: Option<PathBuf>, took_ms: u64, outcome: Outcome, output: Vec<String>) -> ActivityId {
    let ended = UnixMillis::now();
    let id = change(|j| {
        let mut entry = new_entry(j, kind, command, dir, ended.earlier_by(took_ms));
        entry.ended = Some(ended);
        entry.outcome = outcome;
        let (id, event) = (entry.id, entry_event(&entry));
        add(j, entry);
        (id, Some(event))
    });
    for line in output {
        append(id, &line);
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    fn command(name: &str) -> CommandLine {
        CommandLine::new(OsStr::new(name), [])
    }

    fn find(id: ActivityId) -> ActivityEntry {
        entries().into_iter().find(|e| e.id == id).unwrap()
    }

    #[test]
    fn follows_a_run_from_start_to_end() {
        let id = begin(ActivityKind::Forge, command("gh-journal-test"), None);
        assert_eq!(find(id).outcome, Outcome::Running);
        append(id, "fetching");
        end(id, Outcome::Failed { reason: "exit code 1".into() });
        let e = find(id);
        assert_eq!(e.output, vec!["fetching"]);
        assert_eq!(e.outcome, Outcome::Failed { reason: "exit code 1".into() });
        assert!(e.ended.is_some_and(|end| end >= e.started));
    }

    #[test]
    fn keeps_only_the_latest_lines_of_a_run() {
        let id = begin(ActivityKind::Ai, command("claude-journal-test"), None);
        for n in 0..MAX_LINES + 5 {
            append(id, &n.to_string());
        }
        let e = find(id);
        assert_eq!(e.output.len(), MAX_LINES);
        assert_eq!(e.omitted_lines, 5);
        assert_eq!(e.output[0], "5");
        end(id, Outcome::Succeeded);
    }

    #[test]
    fn records_a_finished_run_back_dated() {
        record(ActivityKind::Git, command("git-journal-test"), None, 1500, Outcome::Succeeded, vec!["done".into()]);
        let e = entries().into_iter().rev().find(|e| e.command.as_str() == "git-journal-test").unwrap();
        assert_eq!(e.output, vec!["done"]);
        assert_eq!(e.ended.unwrap().as_millis() - e.started.as_millis(), 1500);
    }
}
