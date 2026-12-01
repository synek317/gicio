import { fuzzyMatch, type FuzzyMatch } from './fuzzy';

/** What was typed in Go to file: the name to look for and, after a colon, a line ("main.rs:42"). */
export interface FileQuery { text: string; line: number | null }

export function parseFileQuery(raw: string): FileQuery {
  const typed = raw.trim();
  const m = /^(.*?):(\d+)(?::\d+)?$/.exec(typed);
  if (m) return { text: m[1].trim(), line: Number(m[2]) || null };
  return { text: typed.replace(/:$/, ''), line: null };
}

/** How well a repo-relative path matches. Letters found in the file name count more than the same
 *  letters spread over the folders, unless the query names folders itself (has a slash). */
export function matchPath(query: string, path: string): FuzzyMatch | null {
  const whole = fuzzyMatch(query, path);
  if (!whole || !query.trim() || query.includes('/')) return whole;
  const start = path.lastIndexOf('/') + 1;
  const name = path.slice(start);
  const inName = fuzzyMatch(query, name);
  if (!inName) return whole;
  const prefix = name.toLowerCase().startsWith(query.toLowerCase().replace(/\s+/g, '')) ? 5 : 0;
  return { score: inName.score + 10 + prefix, at: inName.at.map((i) => i + start) };
}
