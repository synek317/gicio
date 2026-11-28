import { api } from './api';
import { tokenize, type Tok } from './highlight';
import { theme } from './themes/theme.svelte';
import type { FileDiff, FileTexts } from './types';

/** `themeId`: the theme the tokens were coloured with. */
interface Entry { sig: string; themeId: string; texts: FileTexts | null; old: Tok[][] | null; new: Tok[][] | null }

/** Full old/new file texts and their syntax tokens, reloaded whenever the file's hunks change and
 *  coloured again when the theme changes (keeping the old colours until the new ones are ready). */
class TextCache {
  entries = $state.raw<Record<string, Entry>>({});

  private set(path: string, e: Entry) {
    this.entries = { ...this.entries, [path]: e };
  }

  /** Call from an effect: it reads the theme, so the effect runs again when the theme changes. */
  ensure(file: FileDiff) {
    const sig = file.hunks.map((h) => h.id).join(',');
    const t = theme.current;
    const have = this.entries[file.path];
    if (file.binary || (have?.sig === sig && have.themeId === t.id)) return;
    const current = () => this.entries[file.path]?.sig === sig && this.entries[file.path]?.themeId === t.id;
    const color = async (texts: FileTexts) => {
      const [o, n] = await Promise.all([tokenize(texts.old, file.oldPath ?? file.path, t.syntax), tokenize(texts.new, file.path, t.syntax)]);
      if (current()) this.set(file.path, { sig, themeId: t.id, texts, old: o, new: n });
    };
    if (have?.sig === sig && have.texts) {
      this.set(file.path, { ...have, themeId: t.id });
      color(have.texts).catch(() => {});
      return;
    }
    this.set(file.path, { sig, themeId: t.id, texts: null, old: null, new: null });
    api
      .fileTexts(file.path)
      .then(async (texts) => {
        if (!current()) return;
        this.set(file.path, { sig, themeId: t.id, texts, old: null, new: null });
        await color(texts);
      })
      .catch(() => {});
  }

  tokens(path: string, side: 'old' | 'new', line: number): Tok[] | null {
    const e = this.entries[path];
    return (side === 'old' ? e?.old : e?.new)?.[line - 1] ?? null;
  }
}

export const texts = new TextCache();
