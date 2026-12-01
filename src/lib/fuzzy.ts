/** A fuzzy match: higher `score` is better; `at`: the indices of `text` the query's letters matched. */
export interface FuzzyMatch { score: number; at: number[] }

/** How well `query` matches `text` as a subsequence, ignoring case and spaces; null for no match.
 *  Consecutive letters and letters at the start of words score more. */
export function fuzzyMatch(query: string, text: string): FuzzyMatch | null {
  const q = query.toLowerCase().replace(/\s+/g, '');
  if (!q) return { score: 0, at: [] };
  const t = text.toLowerCase();
  let score = 0;
  let last = -1;
  const at: number[] = [];
  for (const ch of q) {
    const i = t.indexOf(ch, last + 1);
    if (i < 0) return null;
    const wordStart = i === 0 || /[\s\-_/.·(]/.test(t[i - 1]) || (text[i] !== t[i] && text[i - 1] === t[i - 1]);
    score += (i === last + 1 ? 3 : 0) + (wordStart ? 2 : 0) + 1;
    at.push(i);
    last = i;
  }
  return { score: score - t.length / 100, at };
}

/** The score of `fuzzyMatch`, null for no match. */
export function fuzzyScore(query: string, text: string): number | null {
  return fuzzyMatch(query, text)?.score ?? null;
}
