import { app } from './state.svelte';

const scroller = () => document.getElementById('diff-scroll');
const headHeight = () => document.querySelector<HTMLElement>('.chunk-head')?.offsetHeight ?? 0;

/** Key of a file block in the current view, for its collapsed state. */
export function blockKey(path: string): string {
  const v = app.view;
  const id = v?.kind === 'chunk' ? v.id : v?.kind ?? '';
  return `${id}|${path}`;
}

/** The file block at the top of the viewport (index into `.file-block` elements). */
function currentIndex(blocks: HTMLElement[]): number {
  const top = (scroller()?.scrollTop ?? 0) + headHeight() + 8;
  let idx = 0;
  blocks.forEach((b, i) => {
    if (b.offsetTop <= top) idx = i;
  });
  return idx;
}

export function jumpFile(delta: number) {
  const sc = scroller();
  const blocks = [...document.querySelectorAll<HTMLElement>('.file-block')];
  if (!sc || !blocks.length) return;
  const target = blocks[currentIndex(blocks) + delta];
  if (!target) return app.toast(delta > 0 ? 'Last file of this step. Space goes to the next step.' : 'First file of this step.');
  sc.scrollTo({ top: target.offsetTop - headHeight(), behavior: 'smooth' });
  const path = target.dataset.path;
  const first = app.viewHunks.find((h) => h.path === path);
  if (first) app.focusedHunk = first.id;
}

/** Scrolls the file block after `block` to the top (under the step header) and focuses its first hunk. */
export function showNextFile(block: HTMLElement | undefined) {
  requestAnimationFrame(() => {
    const blocks = [...document.querySelectorAll<HTMLElement>('.file-block')];
    const next = block ? blocks[blocks.indexOf(block) + 1] : undefined;
    if (!next) return;
    scroller()?.scrollTo({ top: next.offsetTop - headHeight(), behavior: 'smooth' });
    const first = app.viewHunks.find((h) => h.path === next.dataset.path);
    if (first) app.focusedHunk = first.id;
  });
}

/** Brings a file of the step on screen to the top (unfolded) and focuses its first hunk. */
export function scrollToFile(path: string) {
  setCollapsed(path, false);
  requestAnimationFrame(() => {
    const block = document.querySelector<HTMLElement>(`.file-block[data-path="${CSS.escape(path)}"]`);
    if (block) scroller()?.scrollTo({ top: block.offsetTop - headHeight(), behavior: 'smooth' });
    const first = app.viewHunks.find((h) => h.path === path);
    if (first) app.focusedHunk = first.id;
  });
}

/** The file whose block is at the top of the viewport. */
export function topFilePath(): string | undefined {
  const blocks = [...document.querySelectorAll<HTMLElement>('.file-block')];
  return blocks[currentIndex(blocks)]?.dataset.path;
}

export function toggleCurrentFile() {
  const path = topFilePath();
  if (path) setCollapsed(path, !app.collapsed[blockKey(path)]);
}

export function setCollapsed(path: string, on: boolean) {
  app.collapsed = { ...app.collapsed, [blockKey(path)]: on };
}

/** Recomputes which file blocks are on screen (the file tree highlights and follows them). */
export function updateVisibleFiles() {
  const sc = scroller();
  if (!sc) return;
  const top = sc.scrollTop + headHeight();
  const bottom = sc.scrollTop + sc.clientHeight;
  const next: Record<string, number> = {};
  for (const b of document.querySelectorAll<HTMLElement>('.file-block')) {
    const path = b.dataset.path;
    if (path && b.offsetTop < bottom && b.offsetTop + b.offsetHeight > top) next[path] = (next[path] ?? 0) + 1;
  }
  if (JSON.stringify(next) !== JSON.stringify(app.onScreen)) app.onScreen = next;
}

/** Keeps `app.onScreen` current while the diff scrolls or changes; returns a cleanup. */
export function trackVisibleFiles(): () => void {
  const sc = scroller();
  let timer: ReturnType<typeof setTimeout> | undefined;
  const later = () => {
    clearTimeout(timer);
    timer = setTimeout(updateVisibleFiles, 50);
  };
  sc?.addEventListener('scroll', later, { passive: true });
  window.addEventListener('resize', later);
  later();
  return () => {
    clearTimeout(timer);
    sc?.removeEventListener('scroll', later);
    window.removeEventListener('resize', later);
    app.onScreen = {};
  };
}
