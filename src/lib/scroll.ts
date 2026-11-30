const rowSelector = (path: string, side: 'old' | 'new', line: number) => `[data-line="${CSS.escape(`${path}|${side}|${line}`)}"]`;

function flash(els: Element[]) {
  for (const el of els) el.classList.add('flash');
  setTimeout(() => els.forEach((el) => el.classList.remove('flash')), 1200);
}

export function scrollToLine(path: string, side: 'old' | 'new', line: number) {
  const el = document.querySelector(rowSelector(path, side, line));
  el?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  if (el) flash([el]);
}

/** Once the view has rendered (e.g. after switching steps), centres the first of `rows` and flashes
 *  them all; when none of them shows up, scrolls to the element with id `fallback` instead. */
export function scrollToRows(path: string, rows: { side: 'old' | 'new'; line: number }[], fallback: string | null) {
  let frames = 0;
  const attempt = () => {
    const els = rows.flatMap((r) => [...document.querySelectorAll(rowSelector(path, r.side, r.line))]);
    if (els.length) {
      els[0].scrollIntoView({ block: 'center', behavior: 'smooth' });
      return flash(els);
    }
    const el = fallback ? document.getElementById(fallback) : null;
    if (el && (!rows.length || frames >= 30)) {
      el.scrollIntoView({ block: 'center', behavior: 'smooth' });
      return flash([el]);
    }
    if (frames++ < 60) requestAnimationFrame(attempt);
  };
  // Two frames: a step switch first scrolls its view to the top.
  requestAnimationFrame(() => requestAnimationFrame(attempt));
}
