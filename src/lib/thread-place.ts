import type { AnchorInput, Hunk, Side } from './types';

/** A diff row showing one of an anchor's lines, and the hunk it is in. Unchanged lines are rows of
 *  the new side: the unified view shows them only there. */
export interface AnchorRow { hunk: string; side: Side; line: number }

/** A step and the hunks (or parts of hunks) it shows. */
export interface StepHunks { id: string; hunks: Hunk[] }

/** Lines an anchor covers; a long range is cut, since its first lines are enough to find it. */
function linesOf(a: AnchorInput): number[] {
  const end = Math.min(Math.max(a.start, a.end), a.start + 500);
  return Array.from({ length: end - a.start + 1 }, (_, i) => a.start + i);
}

function rowOf(h: Hunk, side: Side, line: number): AnchorRow | null {
  const l = h.lines.find((l) => (side === 'old' ? l.oldNo : l.newNo) === line);
  if (!l) return null;
  return l.kind === 'context' && l.newNo != null ? { hunk: h.id, side: 'new', line: l.newNo } : { hunk: h.id, side, line };
}

/** Rows of `hunks` that show the anchor's lines, in line order. */
export function anchorRows(hunks: Hunk[], a: AnchorInput): AnchorRow[] {
  const mine = hunks.filter((h) => h.path === a.path);
  return linesOf(a).flatMap((line) => {
    for (const h of mine) {
      const r = rowOf(h, a.side, line);
      if (r) return [r];
    }
    return [];
  });
}

/** How many lines lie between the anchor's first line and what the hunk shows on that side. */
function distance(h: Hunk, a: AnchorInput): number {
  const [start, len] = a.side === 'old' ? [h.oldStart, h.oldLen] : [h.newStart, h.newLen];
  const end = start + Math.max(len, 1) - 1;
  return a.start < start ? start - a.start : a.start > end ? a.start - end : 0;
}

/** The hunk of the anchor's file closest to its lines, for code no longer (or never) shown in the diff. */
export function nearestHunk(hunks: Hunk[], a: AnchorInput): Hunk | null {
  let best: Hunk | null = null;
  for (const h of hunks) if (h.path === a.path && (!best || distance(h, a) < distance(best, a))) best = h;
  return best;
}

/** The step to show the anchor in: the first one showing its first line (else a later line of it);
 *  when no step shows any, the one with the file's hunk closest to it. `outdated` code is not in the
 *  diff any more, so only the closest hunk counts. */
export function stepOfAnchor(steps: StepHunks[], a: AnchorInput, outdated = false): string | null {
  if (!outdated)
    for (const line of linesOf(a)) {
      const s = steps.find((s) => anchorRows(s.hunks, { ...a, start: line, end: line }).length);
      if (s) return s.id;
    }
  let best: { id: string; d: number } | null = null;
  for (const s of steps) {
    const h = nearestHunk(s.hunks, a);
    const d = h ? distance(h, a) : Infinity;
    if (h && (!best || d < best.d)) best = { id: s.id, d };
  }
  return best?.id ?? null;
}
