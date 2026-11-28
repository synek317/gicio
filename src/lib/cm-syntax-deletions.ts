import { getChunks, getOriginalDoc } from '@codemirror/merge';
import type { Extension, Text } from '@codemirror/state';
import { EditorView, ViewPlugin } from '@codemirror/view';
import { syntaxSource } from './cm-syntax';
import { langFor, LIMIT, type SyntaxSource } from './highlight';
import { SyntaxLines } from './syntax-lines';

/** Which colouring each deleted chunk's lines got; chunks are drawn anew when scrolled back in. */
const painted = new WeakMap<HTMLElement, SyntaxLines>();

/** Colours the removed lines a unified merge view shows, with the diff's highlighter. The merge view
 *  draws them itself and could only colour them with CodeMirror's own parsers, so this recolours
 *  its widgets after each redraw. `before`: the old file's text above the original lines. */
export function syntaxColorsInDeletions(path: string, before = ''): Extension {
  const lang = langFor(path);
  if (!lang) return [];
  return ViewPlugin.fromClass(
    class {
      private source: SyntaxSource | null = null;
      private original: Text | null = null;
      private lines: SyntaxLines | null = null;

      constructor(private readonly view: EditorView) {
        this.schedule();
      }

      update() {
        this.schedule();
      }

      private schedule() {
        this.view.requestMeasure({ key: this, read: () => null, write: () => this.paint() });
      }

      private paint() {
        const { state } = this.view;
        const source = state.facet(syntaxSource);
        const original = getOriginalDoc(state);
        if (source !== this.source || original !== this.original) {
          this.source = source;
          this.original = original;
          this.lines = source && original.length <= LIMIT ? new SyntaxLines(source, lang, before) : null;
        }
        const lines = this.lines;
        if (!lines) return;
        const chunks = getChunks(state)?.chunks ?? [];
        for (const el of this.view.dom.querySelectorAll<HTMLElement>('.cm-deletedChunk')) {
          if (painted.get(el) === lines) continue;
          const at = this.view.posAtDOM(el);
          const chunk = chunks.find((c) => c.fromB === at);
          if (!chunk || chunk.fromA >= chunk.toA) continue;
          const first = original.lineAt(chunk.fromA).number;
          el.querySelectorAll<HTMLElement>('.cm-deletedLine > del').forEach((del, i) => {
            const toks = lines.tokens(original, first + i);
            const text = del.textContent ?? '';
            if (!text || toks.map((t) => t.text).join('') !== text) return;
            del.replaceChildren(
              ...toks.map((t) => {
                const span = document.createElement('span');
                span.style.cssText = t.style;
                span.textContent = t.text;
                return span;
              }),
            );
          });
          painted.set(el, lines);
        }
      }
    },
  );
}
