import type { Discussion } from './types';

/** An open comment the AI has not answered: the reviewer's message is the last one (left without asking
 *  the AI). From To do the AI answers all of these at once, like a submitted review. */
export function awaitsAnswer(t: Discussion): boolean {
  if (t.status !== 'open' || t.busy) return false;
  return t.messages.findLast((m) => m.kind === 'text')?.author.kind === 'human';
}
