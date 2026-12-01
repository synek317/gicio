import { listen } from '@tauri-apps/api/event';
import { inTauri } from './api';
import { runAction } from './hotkeys';

type Direction = 'back' | 'forward';

/** The DOM's numbers of the mouse's side buttons. */
const SIDE_BUTTONS: Record<number, Direction> = { 3: 'back', 4: 'forward' };

/**
 * Makes the mouse's back and forward side buttons go back and forward, like ⌘[ and ⌘].
 * On macOS the app catches them natively (`mouse-nav` events); elsewhere the page sees them.
 */
export function handleMouseNav(): () => void {
  let unlisten: (() => void) | null = null;
  if (inTauri) listen<Direction>('mouse-nav', (e) => runAction(e.payload)).then((u) => (unlisten = u));

  // Keeps the browser from running its own history navigation on the same press.
  const swallow = (e: MouseEvent) => {
    if (SIDE_BUTTONS[e.button]) e.preventDefault();
  };
  const onUp = (e: MouseEvent) => {
    const direction = SIDE_BUTTONS[e.button];
    if (!direction) return;
    e.preventDefault();
    runAction(direction);
  };
  window.addEventListener('mousedown', swallow);
  window.addEventListener('auxclick', swallow);
  window.addEventListener('mouseup', onUp);
  return () => {
    unlisten?.();
    window.removeEventListener('mousedown', swallow);
    window.removeEventListener('auxclick', swallow);
    window.removeEventListener('mouseup', onUp);
  };
}
