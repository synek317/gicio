// The activity log: every program gicio runs in the background (AI CLIs, gh/glab, git talking to a
// server, slow local git, cargo, dotnet…), live, so a long wait shows what it is waiting for.
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { inTauri } from './api';

export type ActivityKind = 'ai' | 'forge' | 'git' | 'tool' | 'lsp' | 'shell';
export type ActivityOutcome = { state: 'running' } | { state: 'succeeded' } | { state: 'failed'; reason: string } | { state: 'interrupted' };

export interface ActivityEntry {
  id: number;
  kind: ActivityKind;
  command: string;
  dir: string | null;
  /** Unix milliseconds. */
  started: number;
  ended: number | null;
  outcome: ActivityOutcome;
  output: string[];
  omittedLines: number;
}

type ActivityEvent = { type: 'entry'; entry: ActivityEntry } | { type: 'output'; id: number; line: string };

/** As many as the backend keeps. */
const MAX_LINES = 500;

class ActivityLog {
  entries = $state<ActivityEntry[]>([]);
  open = $state(false);
  /** The entry an error pointed at: shown expanded and scrolled to. */
  focused = $state<number | null>(null);
  private started = false;

  readonly running = $derived(this.entries.filter((e) => e.outcome.state === 'running'));

  /** Loads what ran so far and follows what comes next. Safe to call more than once. */
  start() {
    if (this.started) return;
    this.started = true;
    if (!inTauri) {
      import('./activity-log-mock').then((m) => (this.entries = m.mockActivity()));
      return;
    }
    listen<ActivityEvent>('activity', (e) => this.apply(e.payload));
    invoke<ActivityEntry[]>('activity_log').then((list) => (this.entries = list)).catch(() => {});
  }

  toggle() {
    this.start();
    this.open = !this.open;
    this.focused = null;
  }

  has(id: number): boolean {
    return this.entries.some((e) => e.id === id);
  }

  /** Opens the log at one run, e.g. the program an error came from. */
  show(id: number) {
    this.start();
    this.focused = id;
    this.open = true;
  }

  /** Forgets the runs that ended. */
  async clear() {
    this.entries = inTauri ? await invoke<ActivityEntry[]>('clear_activity_log') : this.running;
  }

  private apply(ev: ActivityEvent) {
    if (ev.type === 'output') {
      const e = this.entries.find((x) => x.id === ev.id);
      if (!e) return;
      if (e.output.length >= MAX_LINES) {
        e.output.shift();
        e.omittedLines++;
      }
      e.output.push(ev.line);
      return;
    }
    const known = this.entries.find((x) => x.id === ev.entry.id);
    if (known) Object.assign(known, { ...ev.entry, output: known.output, omittedLines: known.omittedLines });
    else this.entries.push(ev.entry);
  }
}

export const activityLog = new ActivityLog();

export const KIND_LABEL: Record<ActivityKind, string> = { ai: 'AI', forge: 'gh/glab', git: 'git', tool: 'tools', lsp: 'LSP', shell: 'shell' };

/** "0.4 s", "12 s", "3 min 05 s", "1 h 02 min". */
export function formatDuration(ms: number): string {
  if (ms < 1000) return `${(ms / 1000).toFixed(1)} s`;
  const s = Math.floor(ms / 1000);
  if (s < 60) return `${s} s`;
  const pad = (n: number) => String(n).padStart(2, '0');
  if (s < 3600) return `${Math.floor(s / 60)} min ${pad(s % 60)} s`;
  return `${Math.floor(s / 3600)} h ${pad(Math.floor(s / 60) % 60)} min`;
}
