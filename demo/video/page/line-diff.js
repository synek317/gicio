// A small line diff (longest common subsequence) for the edits the scripted AI makes: it rebuilds a
// file's hunks after an edit and shows what one AI change did, in gicio's own diff format.
(() => {
  const CONTEXT = 3;
  const split = (text) => (text === '' ? [] : text.replace(/\n$/, '').split('\n'));

  /** Every line of both texts in order: context, removed or added, with its line numbers. */
  function lineOps(oldText, newText) {
    const a = split(oldText);
    const b = split(newText);
    const lcs = Array.from({ length: a.length + 1 }, () => new Uint16Array(b.length + 1));
    for (let i = a.length - 1; i >= 0; i--)
      for (let j = b.length - 1; j >= 0; j--) lcs[i][j] = a[i] === b[j] ? lcs[i + 1][j + 1] + 1 : Math.max(lcs[i + 1][j], lcs[i][j + 1]);
    const ops = [];
    let i = 0;
    let j = 0;
    while (i < a.length || j < b.length) {
      if (i < a.length && j < b.length && a[i] === b[j]) ops.push({ kind: 'context', oldNo: ++i, newNo: ++j, text: a[i - 1] });
      else if (j < b.length && (i === a.length || lcs[i][j + 1] >= lcs[i + 1][j])) ops.push({ kind: 'added', oldNo: null, newNo: ++j, text: b[j - 1] });
      else ops.push({ kind: 'removed', oldNo: ++i, newNo: null, text: a[i - 1] });
    }
    return ops;
  }

  /** The changed lines with up to three lines of context, as gicio hunks; ids are given by `idOf(index)`. */
  function hunks(path, oldText, newText, idOf) {
    const ops = lineOps(oldText, newText);
    const changed = ops.map((o, k) => (o.kind === 'context' ? -1 : k)).filter((k) => k >= 0);
    const ranges = [];
    for (const k of changed) {
      const from = Math.max(0, k - CONTEXT);
      const to = Math.min(ops.length - 1, k + CONTEXT);
      const last = ranges.at(-1);
      if (last && from <= last[1] + 1) last[1] = to;
      else ranges.push([from, to]);
    }
    return ranges.map(([from, to], index) => {
      const lines = ops.slice(from, to + 1);
      const oldLines = lines.filter((l) => l.kind !== 'added');
      const newLines = lines.filter((l) => l.kind !== 'removed');
      const before = ops.slice(0, from);
      return {
        id: idOf(index),
        path,
        oldStart: oldLines[0]?.oldNo ?? Math.max(1, before.filter((l) => l.kind !== 'added').length),
        oldLen: oldLines.length,
        newStart: newLines[0]?.newNo ?? Math.max(1, before.filter((l) => l.kind !== 'removed').length),
        newLen: newLines.length,
        lines,
      };
    });
  }

  window.__demoDiff = { lineOps, hunks };
})();
