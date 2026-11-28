import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { Compartment, type Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import { tags as t, type Tag } from '@lezer/highlight';
import { loadSyntaxTheme } from '../highlight';
import type { ThemeDef } from './catalog';
import { scopeStyler, type ScopeStyle } from './scope-style';

/** CodeMirror tags and the TextMate scopes that colour them in the diff (first one the theme knows wins). */
const TAG_SCOPES: [Tag[], string[]][] = [
  [[t.comment, t.lineComment, t.blockComment, t.docComment], ['comment']],
  [[t.keyword, t.controlKeyword, t.moduleKeyword, t.operatorKeyword], ['keyword.control', 'keyword']],
  [[t.definitionKeyword, t.modifier, t.self], ['storage.modifier', 'storage', 'keyword']],
  [[t.string, t.special(t.string), t.character, t.docString], ['string']],
  [[t.escape, t.regexp], ['constant.character.escape', 'string.regexp', 'string']],
  [[t.number, t.integer, t.float], ['constant.numeric', 'constant']],
  [[t.bool, t.null, t.atom], ['constant.language', 'constant']],
  [[t.typeName, t.className, t.namespace, t.standard(t.typeName)], ['entity.name.type', 'support.type', 'storage.type']],
  [[t.function(t.variableName), t.function(t.propertyName), t.function(t.definition(t.variableName))], ['entity.name.function', 'support.function']],
  [[t.macroName], ['entity.name.function.macro', 'entity.name.function', 'support.function']],
  [[t.propertyName], ['variable.other.property', 'variable.other.member', 'variable']],
  [[t.variableName, t.definition(t.variableName), t.labelName], ['variable.other', 'variable']],
  [[t.special(t.variableName)], ['variable.language', 'variable']],
  [[t.attributeName, t.meta, t.annotation], ['entity.other.attribute-name', 'meta.attribute']],
  [[t.operator], ['keyword.operator']],
  [[t.punctuation, t.bracket, t.separator], ['punctuation']],
  [[t.invalid], ['invalid']],
];

function css(style: ScopeStyle) {
  const fs = style.fontStyle ?? '';
  return {
    ...(style.color ? { color: style.color } : {}),
    ...(fs.includes('italic') ? { fontStyle: 'italic' } : {}),
    ...(fs.includes('bold') ? { fontWeight: 'bold' } : {}),
  };
}

const built = new Map<string, Extension>();

/** Editor colours for a theme: the UI colours for the chrome, the diff's syntax colours for the code. */
async function editorTheme(def: ThemeDef): Promise<Extension> {
  const cached = built.get(def.id);
  if (cached) return cached;
  const style = scopeStyler(await loadSyntaxTheme(def.syntax));
  const specs = TAG_SCOPES.flatMap(([tag, scopes]) => {
    const found = scopes.map(style).find((s) => s);
    return found ? [{ tag, ...css(found) }] : [];
  });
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
        '.cm-matchingBracket': { backgroundColor: 'var(--bg3)', outline: '1px solid var(--border)' },
        '.cm-panels': { backgroundColor: 'var(--bg2)', color: 'var(--fg)' },
        '.cm-tooltip': { backgroundColor: 'var(--bg)', color: 'var(--fg)', border: '1px solid var(--border)' },
      },
      { dark: def.scheme === 'dark' },
    ),
    syntaxHighlighting(HighlightStyle.define(specs)),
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
