/** Whether a repo-relative `path` matches a glob: `*` and `?` stay within a directory, `**` crosses
 *  them, and a pattern without `/` matches the file name anywhere (like the skip patterns). */
export function globMatches(pattern: string, path: string): boolean {
  const p = pattern.trim();
  if (!p) return false;
  return globRegex(p).test(p.includes('/') ? path : (path.split('/').pop() ?? path));
}

function globRegex(p: string): RegExp {
  let re = '';
  for (let i = 0; i < p.length; i++) {
    const c = p[i];
    if (c === '*' && p[i + 1] === '*') {
      re += '.*';
      i += p[i + 2] === '/' ? 2 : 1;
    } else if (c === '*') re += '[^/]*';
    else if (c === '?') re += '[^/]';
    else re += c.replace(/[.+^${}()|[\]\\]/g, '\\$&');
  }
  return new RegExp(`^${re}$`);
}
