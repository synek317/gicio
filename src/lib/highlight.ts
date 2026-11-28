import { createHighlighter, type BundledLanguage, type Highlighter, type ThemedToken } from 'shiki';
import { syntaxName, type SyntaxTheme } from './themes/catalog';

export interface Tok { text: string; style: string; col: number }

const LANGS: Record<string, string> = {
  rs: 'rust', toml: 'toml', md: 'markdown', json: 'json', yml: 'yaml', yaml: 'yaml', ts: 'typescript', js: 'javascript',
  py: 'python', sh: 'shellscript', html: 'html', css: 'css', svelte: 'svelte', go: 'go', c: 'c', h: 'c', cpp: 'cpp',
  cs: 'csharp', csx: 'csharp', csproj: 'xml', props: 'xml', targets: 'xml', xml: 'xml',
};
/** Longer texts are shown without colours. */
export const LIMIT = 1_000_000;

let highlighter: Promise<Highlighter> | null = null;

export function langFor(path: string): string | null {
  return LANGS[path.split('.').pop()?.toLowerCase() ?? ''] ?? null;
}

function plain(code: string): Tok[][] {
  return code.split('\n').map((text) => [{ text, style: '', col: 0 }]);
}

function highlighterWith(theme: SyntaxTheme): Promise<Highlighter> {
  highlighter ??= createHighlighter({ themes: [], langs: [...new Set(Object.values(LANGS))] });
  return highlighter.then(async (h) => {
    if (!h.getLoadedThemes().includes(syntaxName(theme))) await h.loadTheme(theme);
    return h;
  });
}

/** The diff's highlighter, ready to colour code in one syntax theme (the same object for the same theme). */
export interface SyntaxSource { highlighter: Highlighter; theme: string }

const sources = new Map<string, Promise<SyntaxSource>>();

export function syntaxSource(theme: SyntaxTheme): Promise<SyntaxSource> {
  const name = syntaxName(theme);
  let s = sources.get(name);
  if (!s) sources.set(name, (s = highlighterWith(theme).then((highlighter) => ({ highlighter, theme: name }))));
  return s;
}

/** Tokens of one line taken on its own (a search or reference preview); null for unknown languages. */
export function lineTokens(source: SyntaxSource, text: string, path: string): Tok[] | null {
  const lang = langFor(path);
  if (!lang || text.length > LIMIT) return null;
  const res = source.highlighter.codeToTokens(text, { lang: lang as BundledLanguage, theme: source.theme });
  return res.tokens.length === 1 ? toks(res.tokens[0]) : null;
}

/** Tokens per line (index = line number - 1); whole-file tokenization keeps multi-line constructs right. */
export async function tokenize(code: string, path: string, theme: SyntaxTheme): Promise<Tok[][]> {
  const lang = langFor(path);
  if (!lang || code.length > LIMIT) return plain(code);
  const h = await highlighterWith(theme);
  const res = h.codeToTokens(code, { lang: lang as BundledLanguage, theme: syntaxName(theme) });
  return res.tokens.map(toks);
}

/** One line of Shiki's tokens with their CSS and starting columns. */
export function toks(line: ThemedToken[]): Tok[] {
  let col = 0;
  return line.map((t) => {
    const style = t.htmlStyle ? Object.entries(t.htmlStyle).map(([k, v]) => `${k}:${v}`).join(';') : t.color ? `color:${t.color}${fontStyle(t.fontStyle)}` : '';
    const tok = { text: t.content, style, col };
    col += t.content.length;
    return tok;
  });
}

/** Shiki's font style bit flags as CSS. */
function fontStyle(flags: number | undefined): string {
  if (!flags || flags < 0) return '';
  return (flags & 1 ? ';font-style:italic' : '') + (flags & 2 ? ';font-weight:bold' : '') + (flags & 4 ? ';text-decoration:underline' : '');
}
