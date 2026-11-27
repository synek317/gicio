<script lang="ts">
  import type { Snippet } from 'svelte';

  /** A field that looks like an input and opens a panel of option columns under it. The panel stays
   *  open while options are picked; Esc, Enter or a click outside closes it. Arrow keys move within a
   *  column (up / down, Home / End) and between columns (left / right); typing a name jumps to the
   *  option it starts, typing one letter again goes to the next option with that letter. */
  let { summary, title = '', panel, wide = false }: { summary: Snippet; title?: string; panel: Snippet; wide?: boolean } = $props();

  let open = $state(false);
  let field: HTMLButtonElement | undefined = $state();
  let pop: HTMLDivElement | undefined = $state();
  // Fixed under the field, so a dialog's scrolling body does not clip the panel.
  let place = $state('');

  function show() {
    const r = field!.getBoundingClientRect();
    const below = window.innerHeight - r.bottom - 12;
    place = below > 220 ? `left:${r.left}px; top:${r.bottom + 4}px; max-height:${below}px` : `left:${r.left}px; bottom:${window.innerHeight - r.top + 4}px; max-height:${r.top - 12}px`;
    open = true;
    requestAnimationFrame(() => {
      if (!pop) return;
      // Kept inside the window when the panel is wider than the room right of the field.
      const over = pop.getBoundingClientRect().right - (window.innerWidth - 8);
      if (over > 0) pop.style.left = `${Math.max(8, r.left - over)}px`;
      (pop.querySelector<HTMLElement>('.picker-opt.current') ?? pop.querySelector<HTMLElement>('.picker-opt'))?.focus();
    });
  }

  function close(refocus = true) {
    if (!open) return;
    open = false;
    if (refocus) field?.focus();
  }

  function outside(e: MouseEvent) {
    if (open && !pop?.contains(e.target as Node) && !field?.contains(e.target as Node)) close(false);
  }

  /** The option `dy` places away in the same column, or at the same height `dx` columns away. */
  function move(from: HTMLElement, dx: number, dy: number) {
    const cols = [...pop!.querySelectorAll<HTMLElement>('.picker-col')];
    const col = from.closest('.picker-col') as HTMLElement;
    const opts = (c: HTMLElement) => [...c.querySelectorAll<HTMLElement>('.picker-opt, .picker-free')];
    const here = opts(col);
    const i = here.indexOf(from);
    if (dy) return here[Math.max(0, Math.min(here.length - 1, i + dy))];
    const next = cols[cols.indexOf(col) + dx];
    if (!next) return null;
    const there = opts(next);
    return there.find((o) => o.classList.contains('current')) ?? there[Math.min(i, there.length - 1)];
  }

  let typed = '';
  let typedAt = 0;

  /** The option of `from`'s column whose label starts with what was typed in the last moment. */
  function seek(from: HTMLElement, ch: string) {
    const now = Date.now();
    typed = (now - typedAt < 800 ? typed : '') + ch.toLowerCase();
    typedAt = now;
    const col = from.closest('.picker-col') ?? pop!;
    const opts = [...col.querySelectorAll<HTMLElement>('.picker-opt')];
    const label = (o: HTMLElement) => (o.querySelector('.picker-label')?.textContent ?? '').toLowerCase();
    const repeat = [...typed].every((c) => c === typed[0]);
    const hits = opts.filter((o) => label(o).startsWith(repeat ? typed[0] : typed));
    if (!hits.length) return null;
    // The same letter again cycles through the options starting with it.
    return repeat && typed.length > 1 ? hits[(hits.indexOf(from) + 1) % hits.length] : hits[0];
  }

  function key(e: KeyboardEvent) {
    const at = document.activeElement as HTMLElement;
    const inText = at?.tagName === 'INPUT';
    if (e.key === 'Escape' || e.key === 'Enter') {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Enter' && !inText && at?.classList.contains('picker-opt')) at.click();
      close();
      return;
    }
    if (e.key === ' ' && !inText && at?.classList.contains('picker-opt')) {
      e.preventDefault();
      at.click();
      return;
    }
    if (!inText && e.key.length === 1 && !e.metaKey && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      seek(at, e.key)?.focus();
      return;
    }
    typed = '';
    if (e.key === 'Home' || e.key === 'End') {
      if (inText) return;
      e.preventDefault();
      move(at, 0, e.key === 'Home' ? -Infinity : Infinity)?.focus();
      return;
    }
    const d = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }[e.key];
    if (!d || (inText && d[0])) return;
    e.preventDefault();
    move(at, d[0], d[1])?.focus();
  }
</script>

<svelte:window onmousedown={outside} onresize={() => close(false)} />

<div class="picker">
  <button bind:this={field} class="picker-field" class:open {title} aria-haspopup="true" aria-expanded={open} onclick={() => (open ? close() : show())} onkeydown={(e) => e.key === 'ArrowDown' && !open && (e.preventDefault(), show())}>
    <span class="picker-summary">{@render summary()}</span><span class="picker-chev">▾</span>
  </button>
  {#if open}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div bind:this={pop} class="picker-pop" class:wide style={place} onkeydown={key}>
      {@render panel()}
    </div>
  {/if}
</div>
