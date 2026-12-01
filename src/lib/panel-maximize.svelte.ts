import { panelVisible } from './panels.svelte';

/** A panel blown up to the whole window: the diff (`main`) or the discussions (`right`). */
export type MaximizablePanel = 'main' | 'right';

export const maximize = $state<{ panel: MaximizablePanel | null }>({ panel: null });

/** The panel last clicked or typed in, which the shortcut blows up. */
let lastPanel: MaximizablePanel = 'main';

function panelOf(target: EventTarget | null): MaximizablePanel | null {
  const el = target instanceof Element ? target : null;
  if (el?.closest('.discussions-panel')) return 'right';
  if (el?.closest('.main')) return 'main';
  return null;
}

/** Follows which panel has the focus (or was last clicked); returns a cleanup. */
export function trackFocusedPanel(): () => void {
  const note = (e: Event) => {
    const p = panelOf(e.target);
    if (p) lastPanel = p;
  };
  window.addEventListener('pointerdown', note, true);
  window.addEventListener('focusin', note, true);
  return () => {
    window.removeEventListener('pointerdown', note, true);
    window.removeEventListener('focusin', note, true);
  };
}

/** Blows the focused panel up to the whole window, or brings the others back. */
export function toggleMaximize() {
  if (maximize.panel) {
    maximize.panel = null;
    return;
  }
  const focused = panelOf(document.activeElement) ?? lastPanel;
  maximize.panel = focused === 'right' && !panelVisible('right') ? 'main' : focused;
}
