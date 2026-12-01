/** Pieces of `text` from `from` on, each matched or not, so matched letters can be drawn bold.
 *  `at`: matched indices into the whole text, ascending. */
export function matchMarks(text: string, at: number[], from = 0): { text: string; hit: boolean }[] {
  const hits = new Set(at);
  const out: { text: string; hit: boolean }[] = [];
  for (let i = from; i < text.length; i++) {
    const hit = hits.has(i);
    const last = out.at(-1);
    if (last && last.hit === hit) last.text += text[i];
    else out.push({ text: text[i], hit });
  }
  return out;
}
