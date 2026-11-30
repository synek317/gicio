import { api } from './api';
import { isCSharpDecl } from './items-csharp';
import { lspUsable } from './lsp';
import type { DiffLine, Hunk } from './types';

export interface Extra { before: number; after: number }

/** First/last old and new line numbers a hunk shows. */
export function edges(h: Hunk) {
  const olds = h.lines.map((l) => l.oldNo).filter((n): n is number => n != null);
  const news = h.lines.map((l) => l.newNo).filter((n): n is number => n != null);
  return { topOld: olds[0], topNew: news[0], botOld: olds.at(-1), botNew: news.at(-1) };
}

/** Room for extra context: up to the neighbouring hunks of the same file and the file's ends. */
export function room(h: Hunk, fileHunks: Hunk[], lineCount: number): Extra {
  const { topNew, botNew } = edges(h);
  if (topNew == null || botNew == null) return { before: 0, after: 0 };
  const others = fileHunks.filter((o) => o.id !== (h.baseId ?? h.id));
  const prevEnd = Math.max(0, ...others.filter((o) => o.newStart + o.newLen - 1 < topNew).map((o) => o.newStart + o.newLen - 1));
  const nextStart = Math.min(lineCount + 1, ...others.filter((o) => o.newStart > botNew).map((o) => o.newStart));
  return { before: Math.max(0, topNew - 1 - prevEnd), after: Math.max(0, nextStart - 1 - botNew) };
}

/** The hunk with `extra` unchanged lines of the new file added above and below. */
export function extendHunk(h: Hunk, extra: Extra, newLines: string[]): Hunk {
  if (!extra.before && !extra.after) return h;
  const { topOld, topNew, botOld, botNew } = edges(h);
  if (topNew == null || botNew == null) return h;
  const ctx = (n: number, delta: number | null): DiffLine => ({ kind: 'context', newNo: n, oldNo: delta == null ? null : n - delta, text: newLines[n - 1] ?? '' });
  const dTop = topOld == null ? null : topNew - topOld;
  const dBot = botOld == null ? null : botNew - botOld;
  const before = Array.from({ length: extra.before }, (_, i) => ctx(topNew - extra.before + i, dTop));
  const after = Array.from({ length: extra.after }, (_, i) => ctx(botNew + 1 + i, dBot));
  return { ...h, lines: [...before, ...h.lines, ...after] };
}

const DECL = /^\s*(pub(\([^)]*\))?\s+)?((async|unsafe|const|export|default|static|extern\s+"\w+")\s+)*(fn|impl|struct|enum|trait|mod|def|function|class|func|interface)\b/;
const FUNCTION_KINDS = [6, 9, 12];

function indentOf(s: string) {
  return s.length - s.trimStart().length;
}

/** Attributes, decorators and doc comments that belong to the item declared on the next line. */
const PREAMBLE = /^(#\[|#!\[|\/\/\/|\/\/!|@|\[)/;

/** Heuristic for files without a language server: the nearest declaration above whose body reaches
 *  past `end`, so an item that ends before the hunk (a `use`, a `mod x;`, the function before) is
 *  skipped instead of being stretched to some closing brace further down. */
function guessRange(lines: string[], start: number, end: number, path: string): [number, number] | null {
  const python = path.endsWith('.py');
  const isDecl = path.endsWith('.cs') ? isCSharpDecl : (l: string) => DECL.test(l);
  for (let i = Math.min(start, lines.length); i >= Math.max(1, start - 2000); i--) {
    if (!isDecl(lines[i - 1] ?? '')) continue;
    const close = itemEnd(lines, i, python);
    if (close != null && close >= end) return [withPreamble(lines, i), close];
  }
  return null;
}

/** Last line of the item declared on line `from` (1-based), or null when its end is not found. */
function itemEnd(lines: string[], from: number, python: boolean): number | null {
  const head = lines[from - 1].trim();
  if (!python && (head.endsWith(';') || (head.includes('{') && head.endsWith('}')))) return from;
  const ind = indentOf(lines[from - 1]);
  for (let i = from + 1; i <= lines.length; i++) {
    const l = lines[i - 1];
    const t = l.trim();
    if (python ? t && indentOf(l) <= ind && !/^[)\]]/.test(t) : indentOf(l) === ind && t.startsWith('}')) return python ? lastFilled(lines, from, i - 1) : i;
  }
  return python ? lastFilled(lines, from, lines.length) : null;
}

/** The last non-blank line in `from..to`. */
function lastFilled(lines: string[], from: number, to: number): number {
  let i = to;
  while (i > from && !lines[i - 1]?.trim()) i--;
  return i;
}

/** Moves the start of an item up over its attributes and doc comments. */
function withPreamble(lines: string[], from: number): number {
  let i = from;
  while (i > 1 && PREAMBLE.test(lines[i - 2].trim())) i--;
  return i;
}

/** Line range of the function (or other item) around new lines `start..end`. */
export async function enclosingRange(path: string, start: number, end: number, lines: string[]): Promise<[number, number] | null> {
  if (lspUsable(path)) {
    const syms = (await api.lspSymbols(path).catch(() => [])).filter((s) => s.start <= start && s.end >= end);
    const pick = (list: typeof syms) => list.sort((a, b) => a.end - a.start - (b.end - b.start))[0];
    const best = pick(syms.filter((s) => FUNCTION_KINDS.includes(s.kind))) ?? pick(syms);
    if (best) return [best.start, best.end];
  }
  return guessRange(lines, start, end, path);
}
