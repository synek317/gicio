import { stepLabel } from './step-labels';
import type { AnchorInput, Chunk, Discussion } from './types';

/** Lines as "path:+start–end" (− for the old side). */
export function anchorWhere(a: AnchorInput): string {
  return `${a.path}:${a.side === 'old' ? '−' : '+'}${a.start}${a.end > a.start ? `–${a.end}` : ''}`;
}

/** What a discussion is about, in a few words: its lines, else its step, else the whole change. */
export function discussionWhere(t: Discussion, chunks: Chunk[]): string {
  if (t.anchor) return anchorWhere(t.anchor);
  if (t.chunk) return `Step ${stepLabel(chunks, t.chunk) ?? ''}`.trim();
  return 'Whole change';
}

/** The step a discussion was started in, with its number: "Step 2.1 · Title". */
export function discussionStep(t: Discussion, chunks: Chunk[]): string | null {
  const c = t.chunk ? chunks.find((c) => c.id === t.chunk) : undefined;
  return c ? `Step ${stepLabel(chunks, c.id) ?? ''} · ${c.title}` : null;
}
