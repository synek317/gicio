// What the AI director sees of gicio: the things it can act on, each with a short ref, and the text of
// a panel. Plain DOM reading; nothing here changes the page except the `data-demo-ref` marks.
(() => {
  const ACTIONABLE = 'button, input, textarea, [role="option"], .item-chip';

  const visible = (el) => {
    if (el.closest('#demo-caption, #demo-cursor')) return false;
    const r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && getComputedStyle(el).visibility !== 'hidden';
  };
  const clean = (t) => (t ?? '').replace(/\s+/g, ' ').trim();

  /** Where an element is: which panel, and for things on a line of code, the file and line. */
  function where(el) {
    const line = el.closest('.line')?.dataset.line;
    if (line) {
      const [path, side, no] = line.split('|');
      return ` on ${path}:${side === 'old' ? '-' : '+'}${no}`;
    }
    const file = el.closest('.file-block')?.dataset.path;
    if (file) return ` for file ${file}${el.closest('.file-head') ? ' (file header)' : ''}`;
    const area = el.closest('.sidebar') ? 'steps' : el.closest('.threads') ? 'right panel' : el.closest('.picker-pop') ? 'picker' : el.closest('.sel-pop') ? 'selection box' : el.closest('.statusbar') ? 'status bar' : el.closest('.topbar') ? 'top bar' : el.closest('.main, .start') ? 'main' : '';
    return area ? ` in ${area}` : '';
  }

  function label(el) {
    if (el.matches('input, textarea')) {
      const kind = el.type === 'checkbox' ? `checkbox${el.checked ? ' (on)' : ' (off)'}` : el.tagName === 'TEXTAREA' ? 'text box' : 'field';
      const name = el.getAttribute('aria-label') || el.closest('label')?.textContent || el.placeholder || el.id;
      return `${kind} "${clean(name).slice(0, 70)}"${el.value && el.type !== 'checkbox' ? ` = "${clean(el.value).slice(0, 40)}"` : ''}`;
    }
    const kind = el.classList.contains('qitem') ? 'step' : el.classList.contains('note-dot') ? 'AI note (?)' : el.classList.contains('finding-dot') ? 'finding (!)' : el.classList.contains('item-chip') ? 'item chip' : el.getAttribute('role') === 'option' ? 'option' : 'button';
    const text = clean(el.textContent) || el.getAttribute('aria-label') || el.title;
    const state = [el.classList.contains('active') && 'active', el.disabled && 'disabled', el.classList.contains('current') && 'chosen'].filter(Boolean).join(', ');
    return `${kind} "${clean(text).slice(0, 80)}"${state ? ` (${state})` : ''}`;
  }

  /** Every visible thing to act on, as `[ref] what "label" where`, refreshed on every call. */
  window.__demoLook = () => {
    document.querySelectorAll('[data-demo-ref]').forEach((el) => el.removeAttribute('data-demo-ref'));
    const out = [];
    let n = 0;
    for (const el of document.querySelectorAll(ACTIONABLE)) {
      // The bar beside every changed line, one per line, would drown the rest: accept_block covers it.
      if (!visible(el) || el.classList.contains('block-bar')) continue;
      const ref = `e${++n}`;
      el.setAttribute('data-demo-ref', ref);
      const r = el.getBoundingClientRect();
      const off = r.bottom < 0 || r.top > innerHeight ? ' (scrolled out of view)' : '';
      out.push(`[${ref}] ${label(el)}${where(el)}${off}`);
    }
    const caption = clean(document.getElementById('demo-caption')?.textContent);
    return [`Caption on screen: ${caption || '(none)'}`, ...out].join('\n');
  };

  // A recorded take names elements by what they are, not by ref (refs change with every look):
  // their label without the value or state, where they are, and which of the same ones it is.
  const candidates = () => [...document.querySelectorAll(ACTIONABLE)].filter((el) => visible(el) && !el.classList.contains('block-bar'));
  const key = (el) => `${label(el).replace(/ = ".*"$/, '').replace(/ \((?:active|disabled|chosen|on|off)(?:, \w+)*\)/g, '')}${where(el)}`;

  /** How to find the element with this ref again, in a later run. */
  window.__demoDescribe = (ref) => {
    const el = document.querySelector(`[data-demo-ref="${ref}"]`);
    if (!el) return null;
    const k = key(el);
    return { key: k, nth: candidates().filter((c) => key(c) === k).indexOf(el) };
  };

  /** Marks the element a description names with a fresh ref and returns that ref, or null. */
  window.__demoFind = (desc) => {
    const el = candidates().filter((c) => key(c) === desc.key)[desc.nth ?? 0];
    if (!el) return null;
    const ref = `found${Date.now()}`;
    el.setAttribute('data-demo-ref', ref);
    return ref;
  };

  /** The text of one panel: `steps`, `main`, `right` or `status`. */
  window.__demoRead = (area) => {
    const el = document.querySelector({ steps: '.sidebar', main: '#diff-scroll, .start', right: '.threads', status: '.statusbar' }[area] ?? 'body');
    return clean(el?.innerText).slice(0, 4000) || '(empty)';
  };
})();
