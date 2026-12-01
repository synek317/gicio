import { go, plan, run } from './actions';
import { reviewWithAi } from './review-actions';
import { api } from './api';
import { settings } from './app-settings.svelte';
import { toBackend, type BackendForm } from './backend-form';
import { baseOf, nothingToReview, stageOf, type StartOptions } from './start-options';
import { app } from './state.svelte';
import type { PullRequestInfo, Snapshot } from './types';

/** Opens (or resumes) the review of `repo` with the given choices. Without `intent` (what the change
 *  should do) a resumed review keeps the one it has and a new one uses the commit messages. With
 *  `fresh` the saved review is moved aside instead of being resumed; `resume` names a kept review to
 *  continue instead of the saved one. `pullRequest` is the request `repo` is the review copy of;
 *  without it a resumed review keeps the one it has. */
export async function openReview(repo: string, o: StartOptions, backend: BackendForm, intent = '', fresh = false, pullRequest: PullRequestInfo | null = null, resume: string | null = null) {
  const withAi = backend.kind !== 'none';
  const snap = await api.openSession(repo, baseOf(o), toBackend(backend), stageOf(o), (withAi && intent.trim()) || null, fresh, pullRequest, resume);
  if (snap.notice) app.toast(snap.notice, 'info', 15000);
  // From the start screen an empty review would be a dead end without any explanation.
  if (!app.snap && !snap.files.length) throw new Error(nothingToReview(o));
  if (!app.snap) app.layout = settings.value.prefs.layout;
  app.applySnapshot(snap);
  app.history = [];
  app.future = [];
  const ignoreWhitespace = !!o.ignoreWhitespace;
  if (ignoreWhitespace !== snap.diffOptions.ignoreWhitespace) await run(api.setDiffOptions({ ignoreWhitespace }));
  if (needsSplitByFiles(snap, o, withAi)) await run(api.planByFiles(o.split));
  // Back where the reviewer left off; a note says how the change moved since then.
  const chunks = app.snap?.chunks ?? snap.chunks;
  const last = chunks.find((c) => c.id === snap.lastChunk) ?? chunks[0];
  if (last) go({ kind: 'chunk', id: last.id }, false);
  if (withAi && o.order === 'ai' && !snap.plannedByAi && snap.files.length) plan(false, o.steps);
  if (withAi && o.aiReview && snap.files.length && !reviewedByAi(snap)) reviewWithAi({ kind: 'all' });
}

/** A resumed review the AI already went through keeps what it found instead of starting again. */
function reviewedByAi(snap: Snapshot): boolean {
  return !!snap.aiConclusions || snap.findings.some((f) => f.source === 'ai');
}

/** A review the AI does not plan, split differently than asked; an AI plan is kept. */
function needsSplitByFiles(snap: Snapshot, o: StartOptions, withAi: boolean): boolean {
  const byFiles = !withAi || o.order === 'files';
  return byFiles && !snap.plannedByAi && snap.files.length > 0 && snap.fileSplit !== o.split;
}
