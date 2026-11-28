// A stand-in for rust-analyzer / csharp-ls over the files of the fixture: hover, go to definition,
// find references and rename, by whole words. Good enough for the demo projects, where every name
// used in the clips is unique.
(() => {
  const E = window.__demoEdits;
  const fx = () => window.__demoFixture;
  const files = () => Object.entries(fx().texts).filter(([, t]) => !t.binary).map(([path, t]) => [path, t.new.split('\n')]);
  const escape = (w) => w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const DEFINES = '(?:fn|struct|enum|trait|type|const|static|mod|class|record|interface|void|bool|int|string|decimal|Task<[^>]*>|Money|Order)';

  /** The word at (`line`, `character`) of the new side of `path`, both 0-based. */
  function wordAt(path, line, character) {
    const text = fx().texts[path]?.new.split('\n')[line] ?? '';
    for (const m of text.matchAll(/[A-Za-z_][A-Za-z0-9_]*/g)) if (character >= m.index && character <= m.index + m[0].length) return m[0];
    return null;
  }

  const location = (path, line, character, preview) => ({ absPath: `${fx().snapshot.repo}/${path}`, repoPath: path, line, character, preview: preview.trim() });

  /** Every whole-word use of `word`, the definition first. */
  function uses(word) {
    const re = new RegExp(`\\b${escape(word)}\\b`, 'g');
    const out = [];
    for (const [path, lines] of files()) lines.forEach((l, i) => { for (const m of l.matchAll(re)) out.push(location(path, i, m.index, l)); });
    return out;
  }

  function definition(word) {
    const re = new RegExp(`\\b${DEFINES}\\s+${escape(word)}\\b`);
    for (const [path, lines] of files()) {
      const i = lines.findIndex((l) => re.test(l));
      if (i >= 0) return location(path, i, lines[i].search(new RegExp(`\\b${escape(word)}\\b`)), lines[i]);
    }
    return null;
  }

  window.__demoLsp = {
    hover(a) {
      const word = wordAt(a.path, a.line, a.character);
      const def = word && definition(word);
      return def ? `\`\`\`${a.path.endsWith('.cs') ? 'csharp' : 'rust'}\n${def.preview.replace(/\s*\{$/, '')}\n\`\`\`` : null;
    },
    definition(a) {
      const word = wordAt(a.path, a.line, a.character);
      const def = word && definition(word);
      return def ? [def] : [];
    },
    references(a) {
      const word = wordAt(a.path, a.line, a.character);
      return word ? uses(word) : [];
    },
    prepareRename: (a) => wordAt(a.path, a.line, a.character),
    /** Renames the word everywhere; returns the lines the rename wrote, to count as the reviewer's own. */
    rename(a) {
      const word = wordAt(a.path, a.line, a.character);
      if (!word) throw new Error('There is nothing to rename here.');
      const re = new RegExp(`\\b${escape(word)}\\b`, 'g');
      let edits = 0;
      const written = [];
      for (const [path, t] of Object.entries(fx().texts)) {
        if (t.binary || !re.test(t.new)) continue;
        const before = t.new;
        const after = before.replace(re, () => (edits++, a.newName));
        E.rewrite(path, after);
        written.push(...E.added(path, before, after));
      }
      return { files: new Set(written.map((k) => k.path)).size, edits, written };
    },
  };
})();
