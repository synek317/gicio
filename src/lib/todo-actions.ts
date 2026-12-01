import { run } from './actions';
import { api } from './api';
import { app } from './state.svelte';
import { aiActionable, type TodoItem } from './todo';

/** How many of `items` the AI can take on by itself. */
export function aiCount(items: TodoItem[]): number {
  const a = aiActionable(items);
  return a.findings.length + a.discussions.length + a.requirements.length;
}

/** Hands everything the AI can do among `items` to it: fixes for findings, answers to the comments left
 *  without asking it (as one task) and the unmet requirements. Its code changes land as steps at the end. */
export async function handToAi(items: TodoItem[]) {
  const a = aiActionable(items);
  let ok = true;
  if (a.findings.length) ok = (await run(api.fixFindings(a.findings.map((f) => f.id)))) && ok;
  if (a.discussions.length) ok = (await run(api.answerComments())) && ok;
  if (a.requirements.length) ok = (await run(api.implementRequirements(a.requirements.map((r) => r.id)))) && ok;
  if (ok) app.toast('The AI is working on it. Its changes will show up in To do and as steps at the end.');
}

/** Dismisses the open findings among `items`. */
export function dismissFindings(items: TodoItem[]) {
  const ids = items.flatMap((i) => (i.kind === 'finding' && i.finding.status === 'open' ? [i.finding.id] : []));
  if (ids.length) run(api.setFindingsStatus(ids, 'dismissed'));
}
