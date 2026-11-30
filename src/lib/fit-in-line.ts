/** Keeps an overlay of line buttons inside its code cell: it starts just after the line's text and
 *  slides left over the text when the line is too long for it to fit, instead of wrapping. */
export function fitInLine(node: HTMLElement) {
  const code = node.closest<HTMLElement>('.code');
  if (!code) return;
  const fit = () => {
    node.style.transform = '';
    const over = node.getBoundingClientRect().right - (code.getBoundingClientRect().right - 8);
    if (over > 0) node.style.transform = `translateX(${-over}px)`;
  };
  const ro = new ResizeObserver(fit);
  ro.observe(code);
  ro.observe(node);
  return { destroy: () => ro.disconnect() };
}
