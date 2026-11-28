import { inTauri } from './api';

/** In the macOS app the window has no title bar of its own (tauri.conf.json: `titleBarStyle: Overlay`):
 *  the top bar takes its place and leaves room for the window buttons on its left. */
export const macTitleBar = inTauri && typeof navigator !== 'undefined' && /Mac/.test(navigator.platform);
