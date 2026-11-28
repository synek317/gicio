import { createHighlighter, type BundledLanguage, type Highlighter, type ThemeRegistrationResolved } from 'shiki';
import { syntaxName, type SyntaxTheme } from './themes/catalog';

export interface Tok { text: string; style: string; col: number }

const LANGS: Record<string, string> = {
  rs: 'rust', toml: 'toml', md: 'markdown', json: 'json', yml: 'yaml', yaml: 'yaml', ts: 'typescript', js: 'javascript',
  py: 'python', sh: 'shellscript', html: 'html', css: 'css', svelte: 'svelte', go: 'go', c: 'c', h: 'c', cpp: 'cpp',
  cs: 'csharp', csx: 'csharp', csproj: 'xml', props: 'xml', targets: 'xml', xml: 'xml',
};
const LIMIT = 1_000_000;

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

/** A syntax theme's resolved colours (for the built-in editors). */
export async function loadSyntaxTheme(theme: SyntaxTheme): Promise<ThemeRegistrationResolved> {
  return (await highlighterWith(theme)).getTheme(syntaxName(theme));
}

/** Tokens per line (index = line number - 1); whole-file tokenization keeps multi-line constructs right. */
export async function tokenize(code: string, path: string, theme: SyntaxTheme): Promise<Tok[][]> {
  const lang = langFor(path);
  if (!lang || code.length > LIMIT) return plain(code);
  const h = await highlighterWith(theme);
  const res = h.codeToTokens(code, { lang: lang as BundledLanguage, theme: syntaxName(theme) });
  return res.tokens.map((line) => {
    let col = 0;
    return line.map((t) => {
      const style = t.htmlStyle ? Object.entries(t.htmlStyle).map(([k, v]) => `${k}:${v}`).join(';') : t.color ? `color:${t.color}${fontStyle(t.fontStyle)}` : '';
      const tok = { text: t.content, style, col };
      col += t.content.length;
      return tok;
    });
  });
}

/** Shiki's font style bit flags as CSS. */
function fontStyle(flags: number | undefined): string {
  if (!flags || flags < 0) return '';
  return (flags & 1 ? ';font-style:italic' : '') + (flags & 2 ? ';font-weight:bold' : '') + (flags & 4 ? ';text-decoration:underline' : '');
}
