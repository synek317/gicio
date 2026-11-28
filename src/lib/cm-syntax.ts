import { Facet, RangeSetBuilder, type Extension } from '@codemirror/state';
import { Decoration, EditorView, ViewPlugin, type DecorationSet, type ViewUpdate } from '@codemirror/view';
import { langFor, LIMIT, type SyntaxSource } from './highlight';
import { SyntaxLines } from './syntax-lines';

/** The highlighter in the current theme's colours; the editor theme provides it. */
export const syntaxSource = Facet.define<SyntaxSource, SyntaxSource | null>({ combine: (v) => v[0] ?? null });

const marks = new Map<string, Decoration>();
const mark = (style: string) => marks.get(style) ?? marks.set(style, Decoration.mark({ attributes: { style } })).get(style)!;

/** Colours code in a built-in editor with the diff's highlighter, as you type. `before`: the file's
 *  text above the edited lines, when the editor shows only part of it. */
export function syntaxColors(path: string, before = ''): Extension {
  const lang = langFor(path);
  if (!lang) return [];
  return ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;
      private source: SyntaxSource | null = null;
      private lines: SyntaxLines | null = null;

      constructor(view: EditorView) {
        this.decorations = this.build(view);
      }

      update(u: ViewUpdate) {
        const themed = u.state.facet(syntaxSource) !== this.source;
        if (u.docChanged && this.lines) {
          let first = u.startState.doc.length;
          u.changes.iterChangedRanges((fromA) => (first = Math.min(first, fromA)));
          this.lines.forgetFrom(u.startState.doc.lineAt(first).number);
        }
        if (themed || u.docChanged || u.viewportChanged) this.decorations = this.build(u.view);
      }

      private build(view: EditorView): DecorationSet {
        const { doc } = view.state;
        const source = view.state.facet(syntaxSource);
        if (source !== this.source) {
          this.source = source;
          this.lines = source ? new SyntaxLines(source, lang, before) : null;
        }
        if (!this.lines || doc.length > LIMIT) return Decoration.none;
        const out = new RangeSetBuilder<Decoration>();
        let done = 0;
        for (const { from, to } of view.visibleRanges) {
          for (let n = Math.max(done + 1, doc.lineAt(from).number); n <= doc.lineAt(to).number; n++) {
            const line = doc.line(n);
            for (const t of this.lines.tokens(doc, n)) {
              const a = line.from + t.col;
              const b = Math.min(line.to, a + t.text.length);
              if (t.style && b > a) out.add(a, b, mark(t.style));
            }
            done = n;
          }
        }
        return out.finish();
      }
    },
    { decorations: (p) => p.decorations },
  );
}
