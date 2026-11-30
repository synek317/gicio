import { getCurrentWindow, LogicalSize, currentMonitor } from '@tauri-apps/api/window';
import { inTauri } from './api';

/** The app window is as small as the start screen's card while it is shown, and as big as the reviewer
 *  left it (first: most of the screen) during a review. Both are centred on the screen. */

const REVIEW_KEY = 'gicio.reviewWindow';
const REVIEW_DEFAULT = { width: 1500, height: 950 };
const REVIEW_MIN = { width: 900, height: 600 };

let mode: 'start' | 'review' | null = null;

/** Keeps the review size (logical pixels) for the next review, unless the window is maximized. */
async function rememberReviewSize() {
  const w = getCurrentWindow();
  if (await w.isMaximized()) return;
  const size = (await w.innerSize()).toLogical(await w.scaleFactor());
  localStorage.setItem(REVIEW_KEY, JSON.stringify({ width: Math.round(size.width), height: Math.round(size.height) }));
}

function savedReviewSize(): { width: number; height: number } {
  try {
    const s = JSON.parse(localStorage.getItem(REVIEW_KEY) ?? 'null');
    if (s && s.width >= REVIEW_MIN.width && s.height >= REVIEW_MIN.height) return s;
  } catch {
    // Unreadable: the default is used.
  }
  return REVIEW_DEFAULT;
}

/** Fits the window to the start screen's card and puts it in the middle of the screen. */
export async function fitStartWindow(card: HTMLElement) {
  if (!inTauri) return;
  try {
    const w = getCurrentWindow();
    if (mode === 'review') await rememberReviewSize();
    mode = 'start';
    if (await w.isMaximized()) await w.unmaximize();
    const r = card.getBoundingClientRect();
    await w.setMinSize(null);
    await w.setSize(new LogicalSize(Math.ceil(r.width), Math.ceil(r.height)));
    await w.setResizable(false);
    await w.center();
  } catch (e) {
    console.warn('Could not fit the window to the start screen', e);
  }
}

/** Gives a review its room back: the size it had last time (within the screen), centred. */
export async function fitReviewWindow() {
  if (!inTauri || mode === 'review') return;
  mode = 'review';
  try {
    const w = getCurrentWindow();
    const want = savedReviewSize();
    const monitor = await currentMonitor();
    const screen = monitor ? monitor.workArea.size.toLogical(monitor.scaleFactor) : null;
    const width = Math.min(want.width, screen ? screen.width - 40 : want.width);
    const height = Math.min(want.height, screen ? screen.height - 40 : want.height);
    await w.setResizable(true);
    await w.setMinSize(new LogicalSize(REVIEW_MIN.width, REVIEW_MIN.height));
    await w.setSize(new LogicalSize(Math.max(width, REVIEW_MIN.width), Math.max(height, REVIEW_MIN.height)));
    await w.center();
  } catch (e) {
    console.warn('Could not size the window for the review', e);
  }
}
