import { api } from './api';
import { confirm } from './confirm';
import { settings } from './app-settings.svelte';
import { changedKeys, parseKey } from './keys';
import { hunkProgress } from './progress';
import { go, leaveEditor, leaveReview } from './nav';
import { draftOf, stashStartDraft } from './start-draft';
import { scrollToRows } from './scroll';
import { anchorRows, nearestHunk, stepOfAnchor } from './discussion-place';
import { blockKey, setCollapsed } from './files-nav';
import { afterAccept } from './blank-lines';
import { showPanel } from './panels.svelte';
import { previewOff } from './preview';
import { retryKind } from './retry';
import { autoPostComment } from './auto-post-comment';
import { requestKind } from './request-kind';
import { adoptTextLines, selectedTextLines } from './text-selection';
export { scrollToLine } from './scroll';
import { app } from './state.svelte';
import type { AnchorInput, Hunk, MarkStatus, SendMode, Snapshot, StepCount } from './types';

export async function run(p: Promise<Snapshot>): Promise<boolean> {
  try {
    app.applySnapshot(await p);
    return true;
  } catch (e) {
    app.fail(e);
    return false;
  }
}

export { back, forward, go } from './nav';

/** What the mark keys act on: the selected lines, else the lines of the text selected in the diff
 *  (whole, as if selected in the gutter), else the focused hunk. */
function targetKeys(): string[] {
  if (app.selection.length) return app.selection;
  const text = selectedTextLines();
  if (text && adoptTextLines(text)) return app.selection;
  const h = app.focusedHunk ? app.viewHunkMap.get(app.focusedHunk) : undefined;
  return h ? changedKeys(h) : [];
}

export async function markKeys(keys: string[], status: MarkStatus | null, advance = true) {
  if (!keys.length) return;
  if (await run(api.setMarks(keys.map(parseKey), status))) {
    if (advance) app.selection = [];
    if (status && advance) focusNextPending();
    if (status === 'accepted') afterAccept(new Set(keys.map((k) => parseKey(k).path)), (rest) => markKeys(rest, 'accepted', false));
  }
  previewOff();
}

export const markTarget = (status: MarkStatus | null) => markKeys(targetKeys(), status);

export async function markView(status: MarkStatus) {
  const keys = app.orderedKeys.filter((k) => !app.marks.has(k));
  await markKeys(keys, status);
}

export async function acceptRestAndNext() {
  await markView('accepted');
  if (settings.value.prefs.autoAdvance) nextPendingChunk();
}

export function focusHunk(id: string | null) {
  app.focusedHunk = id;
  if (id) document.getElementById(`hunk-${id}`)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
}

export function moveFocus(delta: number) {
  const hs = app.viewHunks;
  if (!hs.length) return;
  const i = hs.findIndex((h) => h.id === app.focusedHunk);
  const next = Math.min(hs.length - 1, Math.max(0, i < 0 ? 0 : i + delta));
  focusHunk(hs[next].id);
}

function focusNextPending() {
  const hs = app.viewHunks;
  const cur = hs.findIndex((h) => h.id === app.focusedHunk);
  if (cur >= 0 && hunkProgress(hs[cur], app.marks).pending > 0) return;
  const order = [...hs.slice(cur + 1), ...hs.slice(0, Math.max(cur, 0))];
  const next = order.find((h) => hunkProgress(h, app.marks).pending > 0);
  if (next) focusHunk(next.id);
}

export function moveChunk(delta: number) {
  const cs = app.snap?.chunks ?? [];
  const v = app.view;
  const i = v?.kind === 'chunk' ? cs.findIndex((c) => c.id === v.id) : -1;
  const next = cs[Math.min(cs.length - 1, Math.max(0, i + delta))];
  if (next) go({ kind: 'chunk', id: next.id });
}

/** Goes to the next step with pending lines, after the current one; false when there is none. */
export function goNextPendingStep(): boolean {
  const cs = app.snap?.chunks ?? [];
  const v = app.view;
  const i = v?.kind === 'chunk' ? cs.findIndex((c) => c.id === v.id) : -1;
  const order = [...cs.slice(i + 1), ...cs.slice(0, Math.max(i, 0))];
  const next = order.find((c) => app.chunkProgress(c).pending > 0);
  if (next) go({ kind: 'chunk', id: next.id });
  return !!next;
}

/** The next step with pending lines; after the last one, To do; when that is empty too, finishing. */
export function nextPendingChunk() {
  if (goNextPendingStep()) return;
  if (app.hasTodo) {
    if (app.view?.kind !== 'todo') app.toast('All steps done. Showing what is left in To do.');
    app.todoSeen.clear();
    go({ kind: 'todo' });
  } else if (app.overall.total) app.showFinish = true;
}

/** Selection by gutter: plain click starts, shift extends, cmd toggles. */
export function selectLine(key: string, mode: 'set' | 'extend' | 'toggle') {
  const order = app.orderedKeys;
  app.selHead = key;
  if (mode === 'toggle') {
    app.selection = app.selSet.has(key) ? app.selection.filter((k) => k !== key) : [...app.selection, key];
    app.selAnchor = key;
    return;
  }
  if (mode === 'extend' && app.selAnchor) {
    const a = order.indexOf(app.selAnchor);
    const b = order.indexOf(key);
    if (a >= 0 && b >= 0) {
      app.selection = order.slice(Math.min(a, b), Math.max(a, b) + 1);
      return;
    }
  }
  app.selection = [key];
  app.selAnchor = key;
}

function currentAnchor(): AnchorInput | null {
  if (app.selection.length) {
    const keys = app.selection.map(parseKey);
    const first = keys[0];
    const same = keys.filter((k) => k.path === first.path && k.side === first.side).map((k) => k.line);
    return { path: first.path, side: first.side, start: Math.min(...same), end: Math.max(...same) };
  }
  const h = app.focusedHunk ? app.viewHunkMap.get(app.focusedHunk) : undefined;
  if (!h) return null;
  if (h.newLen > 0) return { path: h.path, side: 'new', start: h.newStart, end: h.newStart + h.newLen - 1 };
  return { path: h.path, side: 'old', start: h.oldStart, end: h.oldStart + Math.max(h.oldLen, 1) - 1 };
}

/** The step on screen, which new discussions belong to. */
export const stepOnScreen = () => (app.view?.kind === 'chunk' ? app.view.id : null);

/** A new discussion: about the selected lines in the box next to them; else, in the box of the
 *  discussions panel, about the focused hunk, else the current step, else the whole change. */
export function openComposer(anchored = true) {
  // Selected text counts as its whole lines selected; with no changed line, the panel's box takes it.
  const text = anchored && !app.selection.length ? selectedTextLines() : null;
  if (text && !adoptTextLines(text)) return composeAbout(text.anchor);
  // With lines selected, their own box (next to them) takes it.
  if (anchored && app.selection.length) {
    app.selectionFocus++;
    return;
  }
  const anchor = anchored ? currentAnchor() : null;
  const chunk = stepOnScreen();
  if (!anchor && !chunk) return focusChat();
  composeAbout(anchor);
}

/** A new discussion about `anchor` (null: the step on screen), in the box of the discussions panel. */
export function composeAbout(anchor: AnchorInput | null) {
  showPanel('right');
  app.convScope = 'here';
  app.activeDiscussion = null;
  app.composer = { anchor, chunk: stepOnScreen() };
}

/** Opens the discussion about the whole change. */
export function focusChat() {
  showPanel('right');
  app.convScope = 'whole';
  app.composer = null;
  app.chatFocus++;
}

/** Shows a discussion in the discussions panel, where the box then replies to it. */
export function showDiscussion(t: { id: string }) {
  app.activeDiscussion = t.id;
  app.composer = null;
  showPanel('right');
  app.convScope = 'here';
}

const COMMENT_TOAST = 'Comment left. It waits in To do, the last step, where the AI can answer all comments at once.';

/** After a comment is left in `discussion`: posts it to the pull or merge request when that is set to
 *  happen right away, and says where it went. */
async function afterComment(discussion: string) {
  const posted = await autoPostComment(discussion);
  if (posted) app.toast(`Comment left and posted to the ${requestKind()}.`);
  else if (posted === null && app.aiOn) app.toast(COMMENT_TOAST);
}

/** Starts a discussion about `anchor` (lines) in `chunk` (a step); both null: the whole change. */
export async function startDiscussion(chunk: string | null, anchor: AnchorInput | null, mode: SendMode, body: string, allowEdits: boolean) {
  if (!body.trim()) return;
  try {
    const id = await api.createDiscussion(chunk, anchor, allowEdits);
    showDiscussion({ id });
    if ((await run(api.sendMessage(id, body, mode, null))) && mode === 'note') await afterComment(id);
  } catch (e) {
    app.fail(e);
  }
}

/** Writes in an existing discussion: the AI answers now (`ask`), or it is a comment (`note`). */
export async function reply(discussion: string, mode: SendMode, body: string, allowEdits: boolean) {
  if ((await run(api.sendMessage(discussion, body, mode, allowEdits))) && mode === 'note') await afterComment(discussion);
}

/** Starts the discussion about the lines or the step picked for the box of the discussions panel. */
/** Starts a discussion about the selected lines, from the box next to them. */
export async function askAboutSelection(mode: SendMode, body: string, allowEdits: boolean) {
  const anchor = currentAnchor();
  if (!anchor) return;
  app.selection = [];
  await startDiscussion(stepOnScreen(), anchor, mode, body, allowEdits);
}

export async function startComposedDiscussion(mode: SendMode, body: string, allowEdits: boolean) {
  const c = app.composer;
  if (!c) return;
  app.composer = null;
  if (c.anchor) app.selection = [];
  await startDiscussion(c.chunk, c.anchor, mode, body, allowEdits);
}

/** Plans the steps with AI: all of them, or with `replan` only those not started. With `stay` (planning
 *  again in the middle of a review) the reviewer is not taken to the first step. */
export async function plan(replan: boolean, steps: StepCount, stay = false) {
  const again = () => plan(replan, steps, stay);
  retryKind('plan', again);
  try {
    app.applySnapshot(await (replan ? api.replanAi(steps) : api.planAi(steps)));
  } catch (e) {
    // Steps planned before it failed stay; the rest is one step per file until it runs again.
    return app.fail(e, { prefix: 'Planning failed', retry: again });
  }
  app.toast(`AI plan ready: ${app.snap?.chunks.length} steps`);
  // Steps arrive while the plan streams in; someone already reviewing a planned step stays there.
  const here = app.view?.kind === 'chunk' ? app.chunk(app.view.id) : undefined;
  const first = app.snap?.chunks.find((c) => app.chunkProgress(c).pending > 0) ?? app.snap?.chunks[0];
  if (first && !replan && !stay && here?.origin.kind !== 'ai') go({ kind: 'chunk', id: first.id });
}


/** Opens a discussion and shows its code: the step with its lines (its own step first, so a
 *  discussion started in a step returns there), scrolled to them. Lines the view already shows stay
 *  in it. Code no longer in the diff (outdated) shows the closest change of its file. */
export function revealDiscussion(t: { id: string; chunk: string | null; anchor: (AnchorInput & { outdated?: boolean }) | null }) {
  showDiscussion(t);
  const a = t.anchor;
  const inStep = (id: string) => app.view?.kind === 'chunk' && app.view.id === id;
  if (!a) {
    if (t.chunk && app.chunk(t.chunk) && !inStep(t.chunk)) go({ kind: 'chunk', id: t.chunk });
    return;
  }
  const shown = a.outdated ? !!nearestHunk(app.viewHunks, a) : anchorRows(app.viewHunks, a).length > 0;
  if (!shown) {
    const chunks = app.snap?.chunks ?? [];
    const ordered = [...chunks.filter((c) => c.id === t.chunk), ...chunks.filter((c) => c.id !== t.chunk)];
    const step = stepOfAnchor(ordered.map((c) => ({ id: c.id, hunks: app.chunkHunks(c) })), a, a.outdated);
    if (step) {
      if (!inStep(step)) go({ kind: 'chunk', id: step });
    } else if (app.files.has(a.path)) go({ kind: 'file', path: a.path });
    else if (t.chunk && app.chunk(t.chunk) && !inStep(t.chunk)) go({ kind: 'chunk', id: t.chunk });
  }
  showAnchor(a);
}

/** Scrolls the view to the anchor's lines, unfolding its file, and focuses their hunk. */
function showAnchor(a: AnchorInput & { outdated?: boolean }) {
  const rows = a.outdated ? [] : anchorRows(app.viewHunks, a);
  const hunk = rows[0]?.hunk ?? nearestHunk(app.viewHunks, a)?.id ?? null;
  if (!hunk) return;
  app.focusedHunk = hunk;
  if (app.collapsed[blockKey(a.path)]) setCollapsed(a.path, false);
  scrollToRows(a.path, rows, `hunk-${hunk}`);
}

/** Throws away all progress for this review and goes back to the start screen, filled in with its choices. */
export async function startOver() {
  const msg = 'Start this review over? All accepted/later marks, the queue and discussions are discarded, and you go back to the start screen. Code is not touched.';
  if (settings.value.prefs.confirmStartOver && !(await confirm(msg, 'Start over'))) return;
  if (!app.snap || !leaveEditor()) return;
  const draft = draftOf(app.snap, settings.value.start.order);
  if (!(await run(api.resetReview()))) return;
  stashStartDraft(draft);
  leaveReview();
}

export function currentChunkId(): string | null {
  const v = app.view;
  if (v?.kind === 'chunk') return v.id;
  for (const h of app.history.toReversed()) if (h.view.kind === 'chunk') return h.view.id;
  return null;
}

/** Opens a repo file in the main window (editable, with the language server). */
export function editFile(path: string, line: number | null = null) {
  go({ kind: 'source', title: path, absPath: `${app.snap!.repo}/${path}`, repoPath: path, line });
}

/** Shows a diff line wherever it is: the step containing it, else the file view of the diff. */
export function revealLine(path: string, side: 'old' | 'new', line: number) {
  const holds = (h: { path: string; lines: { oldNo: number | null; newNo: number | null }[] }) =>
    h.path === path && h.lines.some((l) => (side === 'old' ? l.oldNo : l.newNo) === line);
  const chunk = app.snap?.chunks.find((c) => app.chunkHunks(c).some(holds));
  if (!app.viewHunks.some(holds)) go(chunk ? { kind: 'chunk', id: chunk.id } : { kind: 'file', path });
  // Waits until the line is drawn: a large step takes a while.
  scrollToRows(path, [{ side, line }], null);
}

/** Lines the selection (or focused hunk) covers, for anchoring comments or an AI review. */
export function selectionAnchor(): AnchorInput | null {
  return currentAnchor();
}

/** Closes the in-place editor; unsaved changes are discarded only after asking. */
export async function closeEditor(): Promise<boolean> {
  if (app.editing && app.editorDirty && !(await confirm('Discard changes?'))) return false;
  app.editorDirty = false;
  app.editing = null;
  return true;
}

/** Where the cursor goes when editing a hunk: the line under the pointer, else its first added line. */
function editTarget(h: Hunk): number | null {
  const news = h.lines.filter((l) => l.newNo != null);
  const p = app.pointerCode;
  if (p && p.path === h.path && news.some((l) => l.newNo === p.line)) return p.line;
  return (news.find((l) => l.kind === 'added') ?? news[0])?.newNo ?? null;
}

/** Edits a hunk right in the diff, with the cursor on `line` (default: see `editTarget`). */
export async function editHunk(id: string, line: number | null = null) {
  const h = app.viewHunkMap.get(id);
  if (!h || app.files.get(h.path)?.status === 'deleted') return;
  if (app.editing?.hunk !== id && !(await closeEditor())) return;
  const target = line ?? editTarget(h);
  const row = target == null ? null : document.querySelector(`#hunk-${CSS.escape(id)} [data-line="${CSS.escape(`${h.path}|new|${target}`)}"]`);
  const top = document.getElementById('diff-scroll')?.getBoundingClientRect().top ?? 0;
  app.focusedHunk = id;
  app.editing = { hunk: id, line: target, offset: row ? row.getBoundingClientRect().top - top : null };
}

export function editFocused() {
  if (app.view?.kind === 'source') return;
  const h = app.focusedHunk ? app.viewHunkMap.get(app.focusedHunk) : app.viewHunks[0];
  if (h) editHunk(h.id);
}

/** Edits the diff line in place when it is on screen, else opens the file at it. */
export function editLine(path: string, line: number) {
  const h = app.viewHunks.find((h) => h.path === path && h.lines.some((l) => l.newNo === line));
  if (h) editHunk(h.id, line);
  else editFile(path, line);
}
