/** How well `query` matches `text` as a subsequence, ignoring case: higher is better, null for no
 *  match. Consecutive letters and letters at the start of words score more. */
export function fuzzyScore(query: string, text: string): number | null {
  const q = query.toLowerCase().replace(/\s+/g, '');
  if (!q) return 0;
  const t = text.toLowerCase();
  let score = 0;
  let at = -1;
  for (const ch of q) {
    const i = t.indexOf(ch, at + 1);
    if (i < 0) return null;
    const wordStart = i === 0 || /[\s\-/.·(]/.test(t[i - 1]);
    score += (i === at + 1 ? 3 : 0) + (wordStart ? 2 : 0) + 1;
    at = i;
  }
  return score - t.length / 100;
}
