// Code edits of the scripted AI: rewrites a file of the fixture, rebuilds its hunks, moves marks,
// notes, findings and conversations with their lines, and keeps each edit as an AI change that can be
// shown, accepted or rejected.
(() => {
  const D = window.__demoDiff;
  const fx = () => window.__demoFixture;
  const s = () => fx().snapshot;
  /** change id → { path, before, after } */
  const edits = new Map();
  let revision = 0;

  /** 1-based line of the new text of `path` containing `at`, or null. */
  function lineAt(path, at) {
    const i = (fx().texts[path]?.new ?? '').split('\n').findIndex((l) => l.includes(at));
    return i < 0 ? null : i + 1;
  }

  /** Where each line of `before` ended up in `after` (lines that are gone are missing). */
  function lineMap(before, after) {
    return new Map(D.lineOps(before, after).filter((o) => o.kind === 'context').map((o) => [o.oldNo, o.newNo]));
  }

  /** Moves everything pinned to new-side lines of `path` along with an edit from `before` to `after`. */
  function remap(path, before, after) {
    const map = lineMap(before, after);
    const st = s();
    const onNew = (x) => x.path === path && x.side === 'new';
    st.marks = st.marks.flatMap((m) => (!onNew(m) ? [m] : map.has(m.line) ? [{ ...m, line: map.get(m.line) }] : []));
    for (const c of st.chunks) c.notes = c.notes.flatMap((n) => (!onNew(n) ? [n] : map.has(n.line) ? [{ ...n, line: map.get(n.line) }] : []));
    for (const f of st.findings.filter(onNew)) {
      if (map.has(f.line)) Object.assign(f, { line: map.get(f.line), endLine: map.get(f.endLine) ?? map.get(f.line) });
      else f.outdated = true;
    }
    for (const t of st.threads.filter((t) => t.anchor && onNew(t.anchor))) {
      const [start, end] = [map.get(t.anchor.start), map.get(t.anchor.end)];
      t.anchor = start && end ? { ...t.anchor, start, end } : { ...t.anchor, outdated: true };
    }
  }

  /** Puts `text` in place of the new side of `path`, as if the file had changed on disk. */
  function rewrite(path, text) {
    const file = s().files.find((f) => f.path === path);
    const texts = fx().texts[path];
    const before = texts.new;
    const ids = file.hunks.map((h) => h.id);
    texts.new = text;
    // New ids, as gicio-core gives hunks whose content changed (the UI reloads a file's texts by them).
    const rev = ++revision;
    file.hunks = D.hunks(path, file.status === 'added' ? '' : texts.old, text, (i) => `${(ids[i] ?? ids[0]).split('~')[0]}~${rev}${i < ids.length ? '' : `x${i}`}`);
    // Steps refer to hunks by id: each new hunk takes the place of the old one at its position;
    // hunks that are new join the file's first step.
    const ref = (h) => ({ id: h.id, path, oldStart: h.oldStart, oldLen: h.oldLen, part: null });
    const next = new Map(ids.map((id, i) => [id, file.hunks[i]]));
    const home = s().chunks.find((c) => c.hunks.some((r) => r.id === ids[0]));
    for (const c of s().chunks) c.hunks = c.hunks.flatMap((r) => (r.path !== path ? [r] : next.get(r.id) ? [ref(next.get(r.id))] : []));
    for (const h of file.hunks.slice(ids.length)) home?.hunks.push(ref(h));
    remap(path, before, text);
    return before;
  }

  /** Applies a scripted edit for `thread` and records it as a pending AI change; returns its id. */
  function apply(edit, thread, by) {
    const before = fx().texts[edit.path].new;
    // `text`: the whole new file (a formatter); `replace`: pieces to swap.
    const after = edit.text ?? edit.replace.reduce((text, [from, to]) => {
      if (!text.includes(from)) throw new Error(`demo script: ${edit.path} has no ${JSON.stringify(from.slice(0, 40))}`);
      return text.replace(from, to);
    }, before);
    rewrite(edit.path, after);
    const id = `a${edits.size + 1}`;
    edits.set(id, { path: edit.path, before, after });
    s().changes.push({ id, title: edit.title, by, thread, files: [edit.path], status: 'pending' });
    return id;
  }

  /** What change `id` did, by itself. */
  function diff(id) {
    const e = edits.get(id);
    return [{ path: e.path, oldPath: null, status: 'modified', binary: false, hunks: D.hunks(e.path, e.before, e.after, (i) => `${id}h${i}`) }];
  }

  /** The lines change `id` wrote, as line keys. */
  function written(id) {
    const e = edits.get(id);
    return D.lineOps(e.before, e.after).filter((o) => o.kind === 'added').map((o) => ({ path: e.path, side: 'new', line: o.newNo }));
  }

  /** Undoes change `id`. */
  function revert(id) {
    const e = edits.get(id);
    rewrite(e.path, e.before);
  }

  /** The lines of `after` that are new compared with `before`, as line keys of `path`. */
  function added(path, before, after) {
    return D.lineOps(before, after).filter((o) => o.kind === 'added').map((o) => ({ path, side: 'new', line: o.newNo }));
  }

  window.__demoEdits = { lineAt, apply, diff, written, revert, rewrite, added };
})();
