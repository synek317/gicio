// Browser-only stand-in for the kept reviews of the start screen (`npm run dev`). `?kept=0` simulates
// none kept.
import type { KeptReview } from './kept-reviews';

const HOUR = 60 * 60 * 1000;
const now = Date.now();
const base = { path: '/Users/me/code/gicio/.git/gicio/review-uncommitted.json', setAside: false, progress: null, discussions: 0 };

let kept: KeptReview[] = [
  { ...base, name: 'review-uncommitted.json', created: now - 26 * HOUR, modified: now - 2 * HOUR, progress: { marked: 30, total: 75 }, discussions: 3 },
  { ...base, name: 'review-uncommitted.1764400000.json', setAside: true, created: now - 5 * 24 * HOUR, modified: now - 4 * 24 * HOUR, progress: { marked: 75, total: 75 }, discussions: 1 },
  { ...base, name: 'review-uncommitted.1764000000.json', setAside: true, created: null, modified: now - 40 * 24 * HOUR },
];

export async function mockKept(cmd: string, args: Record<string, any>): Promise<unknown> {
  switch (cmd) {
    case 'kept_reviews':
      return new URLSearchParams(location.search).get('kept') === '0' ? [] : structuredClone(kept);
    case 'discard_kept_reviews':
      kept = kept.filter((k) => !(args.names as string[]).includes(k.name));
      return null;
  }
  throw new Error(`unknown command ${cmd}`);
}
