import { changedKeys, keyOf } from './keys';
import { notifications, type NoticeKind } from './notifications.svelte';
import { toAppError } from './app-error';
import { hunksProgress, progressState, type Progress, type ProgressState } from './progress';
import { withDiscussions } from './step-state';
import { sliceHunk } from './slice';
import { todoItems, type TodoKind } from './todo';
import type { TextLines } from './text-selection';
import type { Finding, AnchorInput, Chunk, FileDiff, Hunk, JobInfo, LspStatus, MarkStatus, Note, Snapshot, SourceLocation, Discussion } from './types';

export type View =
  | { kind: 'chunk'; id: string }
  /** Everything still waiting for a decision, with the lines put off for later. */
  | { kind: 'todo' }
  | { kind: 'file'; path: string }
  /** `col` / `len`: a range of `line` to select (UTF-16), e.g. a search match; else the whole line. */
  | { kind: 'source'; title: string; absPath: string; repoPath: string | null; line: number | null; col?: number; len?: number }
  | { kind: 'refs'; title: string; locs: SourceLocation[] }
  | { kind: 'change'; id: string };
export interface HistoryEntry { view: View; scroll: number }
export interface HoverInfo { x: number; y: number; text: string }
/** `text`: the text selected in the diff when the click was on it, taken as whole lines. */
export interface ContextMenu { x: number; y: number; path: string; side: 'old' | 'new'; line: number; character: number; text: TextLines | null }

/** All UI state; the backend snapshot is the source of truth for review data. */
class AppState {
  snap = $state<Snapshot | null>(null);
  view = $state<View | null>(null);
  history = $state<HistoryEntry[]>([]);
  future = $state<HistoryEntry[]>([]);
  layout = $state<'split' | 'unified'>('split');
  selection = $state<string[]>([]);
  selAnchor = $state<string | null>(null);
  /** The line the selection was last extended to, where the pointer is; the popover sits there. */
  selHead = $state<string | null>(null);
  focusedHunk = $state<string | null>(null);
  /** Text to prefill the next composer with (e.g. from a finding). */
  composerDraft = $state('');
  /** A new discussion about lines or a step (the whole change has its own card). */
  composer = $state<{ anchor: AnchorInput | null; chunk: string | null } | null>(null);
  activeDiscussion = $state<string | null>(null);
  /** Bumped to put the cursor in the box of the discussions panel. */
  chatFocus = $state(0);
  /** Bumped to put the cursor in the box next to the selection. */
  selectionFocus = $state(0);
  /** Which discussion history the panel shows: what is on screen (the step) or the whole change. */
  convScope = $state<'here' | 'whole'>('here');
  /** Hunk (view id) being edited in place; the editor opens at `line` (new side), which was `offset`
   *  pixels below the top of the diff scroller, so the code stays where it was on screen.
   *  `change`: a hunk of that AI change, edited in its own view (see `change-edit.svelte.ts`). */
  editing = $state<{ hunk: string; line: number | null; offset: number | null; change?: string } | null>(null);
  sidebarTab = $state<'steps' | 'files' | 'search'>('steps');
  /** The description of the change and its check, in a window over the review. */
  descriptionOpen = $state(false);
  /** The To do list shows only one kind of item; null: all of them. */
  todoFilter = $state<TodoKind | null>(null);
  /** The To do item last shown with Space, highlighted in the list. */
  todoFocus = $state<string | null>(null);
  /** Items Space already showed in this pass through the To do list. */
  todoSeen = new Set<string>();
  reviewSettingsOpen = $state(false);
  /** The dialog that splits the review into steps again. */
  replanOpen = $state(false);
  lsp = $state<LspStatus>({ state: 'off', server: null, extensions: [], install: null });
  /** The language server prompt: shown by itself when the server is missing (`auto`), opened from the
   *  status bar (`open`), or put away for this session (`closed`). */
  lspPrompt = $state<'auto' | 'open' | 'closed'>('auto');
  hover = $state<HoverInfo | null>(null);
  menu = $state<ContextMenu | null>(null);
  editorDirty = $state(false);
  /** Open rename dialog: where the symbol is (1-based line, UTF-16 column). */
  rename = $state<{ path: string; line: number; character: number } | null>(null);
  /** Bumped when files change under an open file view, so it reloads. */
  fileRev = $state(0);
  /** Code position under the pointer (for F2 rename in the diff). */
  pointerCode: { path: string; line: number; character: number } | null = null;
  /** First key of the block of changed lines whose accept bar is under the pointer. */
  hoverBlock = $state<string | null>(null);
  /** Lines an accept button under the pointer would accept. */
  preview = $state<Set<string>>(new Set());
  /** A file where only blank lines are left unaccepted, waiting for the user's answer. */
  blankPrompt = $state<{ path: string; keys: string[] } | null>(null);
  /** Extra context lines shown around hunks (by hunk view id). */
  expand = $state<Record<string, { before: number; after: number }>>({});
  /** Collapsed file blocks, by `${view id}|${path}`. */
  collapsed = $state<Record<string, boolean>>({});
  jobs = $state<JobInfo[]>([]);
  /** Files whose diff blocks are on screen (path -> count) and the file under the pointer. */
  onScreen = $state<Record<string, number>>({});
  hoverPath = $state<string | null>(null);

  marks = $derived(new Map<string, MarkStatus>((this.snap?.marks ?? []).map((m) => [keyOf(m.path, m.side, m.line), m.status])));
  hunks = $derived(new Map<string, Hunk>((this.snap?.files ?? []).flatMap((f) => f.hunks.map((h) => [h.id, h] as const))));
  files = $derived(new Map<string, FileDiff>((this.snap?.files ?? []).map((f) => [f.path, f])));
  selSet = $derived(new Set(this.selection));

  viewHunks = $derived.by((): Hunk[] => {
    const v = this.view;
    if (!v || !this.snap) return [];
    if (v.kind === 'chunk') {
      const c = this.chunk(v.id);
      return c ? this.chunkHunks(c) : [];
    }
    if (v.kind === 'file') return this.files.get(v.path)?.hunks ?? [];
    if (v.kind === 'todo') return this.snap.files.flatMap((f) => f.hunks).filter((h) => changedKeys(h).some((k) => this.marks.get(k) === 'deferred'));
    return [];
  });
  viewHunkMap = $derived(new Map(this.viewHunks.map((h) => [h.id, h])));

  /** Changed lines of the current view in reading order; drives range selection. */
  orderedKeys = $derived(this.viewHunks.flatMap(changedKeys));

  overall = $derived(hunksProgress(this.snap?.files.flatMap((f) => f.hunks) ?? [], this.marks));

  /** `${path}|${side}|${line}` -> discussions anchored there, for gutter markers. */
  discussionLines = $derived.by(() => {
    const m = new Map<string, Discussion[]>();
    for (const t of this.snap?.discussions ?? []) {
      const a = t.anchor;
      // A discussion whose code is gone, or that is resolved, has no place in the code any more.
      if (!a || a.outdated || t.status === 'resolved') continue;
      for (let l = a.start; l <= a.end; l++) {
        const k = `${a.path}|${a.side}|${l}`;
        m.set(k, [...(m.get(k) ?? []), t]);
      }
    }
    return m;
  });

  /** Each discussion's number: #1 is the first one started in this review, #2 the next, and so on. */
  discussionNo = $derived(new Map((this.snap?.discussions ?? []).map((t, i) => [t.id, i + 1])));

  /** `${path}|${side}|${line}` -> open findings covering that line. */
  findingLines = $derived.by(() => {
    const m = new Map<string, Finding[]>();
    for (const f of this.snap?.findings ?? []) {
      if ((f.status !== 'open' && f.status !== 'fixing') || f.outdated) continue;
      for (let l = f.line; l <= Math.max(f.line, f.endLine); l++) {
        const k = `${f.path}|${f.side}|${l}`;
        m.set(k, [...(m.get(k) ?? []), f]);
      }
    }
    return m;
  });

  /** The step being reviewed: the one on screen, else the last one visited (e.g. while a file is open). */
  stepId = $derived.by((): string | null => {
    const v = this.view;
    if (v?.kind === 'chunk') return v.id;
    for (const h of this.history.toReversed()) if (h.view.kind === 'chunk') return h.view.id;
    return null;
  });
  /** Files of that step. */
  stepPaths = $derived.by(() => {
    const c = this.stepId ? this.chunk(this.stepId) : undefined;
    return new Set(c ? this.chunkHunks(c).map((h) => h.path) : []);
  });

  /** The topmost file of the view that is on screen; the file tree follows it. */
  currentFile = $derived(this.viewHunks.map((h) => h.path).find((p) => this.onScreen[p]) ?? null);

  /** Everything waiting for a decision: AI changes, discussions left for later, findings, unmet requirements. */
  todo = $derived(this.snap ? todoItems(this.snap) : []);
  /** Anything in To do, including lines put off for later. */
  hasTodo = $derived(this.overall.deferred > 0 || this.todo.length > 0);
  /** The review runs with an AI; without one, discussions are the reviewer's own notes. */
  aiOn = $derived(this.snap?.backend.engine.kind !== 'none');
  /** Every changed line accepted, To do empty and the AI idle: the review is done. */
  finished = $derived(
    !!this.snap && this.overall.total > 0 && this.overall.pending === 0 && !this.hasTodo && !this.snap.planning
      && !this.snap.discussions.some((t) => t.busy),
  );
  /** The "review finished" dialog. */
  showFinish = $state(false);

  /** `${path}|${side}|${line}` -> AI notes from the plan. */
  noteLines = $derived.by(() => {
    const m = new Map<string, Note[]>();
    for (const c of this.snap?.chunks ?? [])
      for (const n of (c.notes ?? []).filter((n) => !n.outdated)) {
        const k = `${n.path}|${n.side}|${n.line}`;
        m.set(k, [...(m.get(k) ?? []), n]);
      }
    return m;
  });

  chunk(id: string): Chunk | undefined {
    return this.snap?.chunks.find((c) => c.id === id);
  }

  chunkHunks(c: Chunk): Hunk[] {
    return c.hunks.flatMap((r) => {
      const h = this.hunks.get(r.id);
      return h ? [sliceHunk(h, r)] : [];
    });
  }

  chunkProgress(c: Chunk): Progress {
    return hunksProgress(this.chunkHunks(c), this.marks);
  }

  /** Where a step stands: its lines, and its discussions, which keep it from being done while open. */
  stepState(c: Chunk): ProgressState {
    return withDiscussions(progressState(this.chunkProgress(c)), this.snap?.discussions.filter((t) => t.chunk === c.id) ?? []);
  }

  applySnapshot(s: Snapshot) {
    const cur = this.snap;
    if (cur && cur.baseCommit === s.baseCommit && cur.repo === s.repo && s.version < cur.version) return;
    const was = this.view?.kind === 'chunk' ? this.chunk(this.view.id) : undefined;
    this.snap = s;
    if (this.view?.kind === 'chunk' && !this.chunk(this.view.id)) {
      // The step was re-planned (e.g. while the plan streams in): follow its code to its new step.
      const ids = new Set(was?.hunks.map((h) => h.id));
      const next = s.chunks.find((c) => c.hunks.some((h) => ids.has(h.id))) ?? s.chunks[0];
      this.view = next ? { kind: 'chunk', id: next.id } : null;
    }
    if (!this.view && s.chunks[0]) this.view = { kind: 'chunk', id: s.chunks[0].id };
    if (this.focusedHunk && !this.viewHunkMap.has(this.focusedHunk)) this.focusedHunk = null;
    // The code under an in-place editor changed (an edit elsewhere, the AI): its region is gone.
    // An AI change's own view keeps its editor: saving checks the code did not change meanwhile.
    if (this.editing && !this.editing.change && !this.viewHunkMap.has(this.editing.hunk)) {
      this.editing = null;
      this.editorDirty = false;
    }
    const live = new Set(this.orderedKeys);
    if (this.selection.some((k) => !live.has(k))) this.selection = this.selection.filter((k) => live.has(k));
  }

  jobLog(id: string, line: string) {
    this.jobs = this.jobs.map((j) => (j.id === id ? { ...j, log: [...j.log.slice(-399), line] } : j));
  }

  jobForDiscussion(discussion: string): JobInfo | undefined {
    return this.jobs.findLast((j) => j.discussion === discussion && (j.status === 'running' || j.status === 'queued'));
  }

  /** `ms`: how long it pops up in the corner; it stays in the notification list until dismissed.
   *  `retry` runs the failed step again. */
  toast(text: string, kind: NoticeKind = 'info', ms?: number, retry?: () => void) {
    notifications.push(text, kind, ms, retry);
  }

  /** A failure: says what gicio was doing and why it failed, with the details (every cause, the
   *  failed program and its output) a click away. `prefix` names the step, when the error does not. */
  fail(e: unknown, opts: { prefix?: string; kind?: NoticeKind; ms?: number; retry?: () => void } = {}) {
    const error = toAppError(e);
    const text = opts.prefix ? `${opts.prefix}: ${error.headline}` : error.headline;
    notifications.push(text, opts.kind ?? 'error', opts.ms ?? 15000, opts.retry, error);
  }
}

export const app = new AppState();
