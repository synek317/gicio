import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { Compartment, type Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { syntaxSource as syntaxSourceFacet } from '../cm-syntax';
import { syntaxSource } from '../highlight';
import type { ThemeDef } from './catalog';

/** Turns off CodeMirror's own syntax colours (and its default fallback): the diff's highlighter
 *  colours the code instead, see `syntaxColors`. */
const noTagColours = syntaxHighlighting(HighlightStyle.define([]));

const built = new Map<string, Extension>();

/** Editor colours for a theme: the UI colours for the chrome, the diff's highlighter for the code. */
async function editorTheme(def: ThemeDef): Promise<Extension> {
  const cached = built.get(def.id);
  if (cached) return cached;
  const source = await syntaxSource(def.syntax);
  const ext = [
    EditorView.theme(
      {
        '&': { backgroundColor: 'var(--bg)', color: 'var(--fg)' },
        '.cm-content': { caretColor: 'var(--fg)' },
        '.cm-cursor, .cm-dropCursor': { borderLeftColor: 'var(--fg)' },
        '.cm-gutters': { backgroundColor: 'var(--bg2)', color: 'var(--muted)', borderRight: '1px solid var(--border)' },
        '.cm-activeLine': { backgroundColor: 'color-mix(in srgb, var(--fg) 5%, transparent)' },
        '.cm-activeLineGutter': { backgroundColor: 'var(--bg3)', color: 'var(--fg)' },
        '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection': { backgroundColor: 'var(--sel)' },
        // The selection goes over the code, not under it: line backgrounds (added lines in the
        // in-place editor, find matches) are opaque in some themes and hid it. It lets clicks through.
        '.cm-selectionLayer': { zIndex: '1 !important', pointerEvents: 'none' },
        '.cm-matchingBracket': { backgroundColor: 'var(--bg3)', outline: '1px solid var(--border)' },
        '.cm-panels': { backgroundColor: 'var(--bg2)', color: 'var(--fg)' },
        '.cm-tooltip': { backgroundColor: 'var(--bg)', color: 'var(--fg)', border: '1px solid var(--border)' },
      },
      { dark: def.scheme === 'dark' },
    ),
    noTagColours,
    syntaxSourceFacet.of(source),
  ];
  built.set(def.id, ext);
  return ext;
}

/** A slot for the theme in one editor: put `extension(def)` among its extensions, then call
 *  `apply(view, def)` from an effect so the editor follows theme changes. */
export function themeSlot() {
  const slot = new Compartment();
  return {
    extension: (def: ThemeDef) => slot.of(built.get(def.id) ?? []),
    apply(view: EditorView, def: ThemeDef) {
      let live = true;
      editorTheme(def).then((ext) => live && view.dispatch({ effects: slot.reconfigure(ext) }));
      return () => (live = false);
    },
  };
}
