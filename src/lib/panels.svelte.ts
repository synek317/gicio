import { settings } from './app-settings.svelte';
import { DEFAULT_PANEL_WIDTH, type PanelPref, type PanelSide } from './panel-prefs';
import { app } from './state.svelte';

const MIN_WIDTH: Record<PanelSide, number> = { left: 180, right: 260 };
/** Largest share of the window one panel may take, so the diff always stays usable. */
const MAX_WINDOW_PERCENT = 40;

function clamp(side: PanelSide, width: number): number {
  const max = Math.max(MIN_WIDTH[side], (window.innerWidth * MAX_WINDOW_PERCENT) / 100);
  return Math.round(Math.min(max, Math.max(MIN_WIDTH[side], width)));
}

export const panelPref = (side: PanelSide): PanelPref => settings.value.prefs.panels[side];

/** Below this window width the right panel steps aside by itself, so the diff keeps its room. */
const NARROW_WINDOW = 1280;
/** `on`: the window is narrow; `shown`: the right panel was brought back anyway (not remembered). */
const narrow = $state({ on: false, shown: false });

export function trackWindowWidth(width: number) {
  const on = width < NARROW_WINDOW;
  if (on === narrow.on) return;
  narrow.on = on;
  narrow.shown = false;
}

/** Whether a panel is on screen: as the reviewer left it, except the right one in a narrow window. */
export function panelVisible(side: PanelSide): boolean {
  const visible = panelPref(side).visible;
  return side === 'right' && narrow.on ? visible && narrow.shown : visible;
}

/** The width on screen, which a window smaller than when it was set can limit. */
export const panelWidth = (side: PanelSide): number => clamp(side, panelPref(side).width);

/** The grid column of a panel. */
export function panelColumn(side: PanelSide): string {
  const { width } = panelPref(side);
  return panelVisible(side) ? `min(${width}px, ${MAX_WINDOW_PERCENT}vw)` : '0px';
}

export function savePanels() {
  settings.save($state.snapshot(settings.value)).catch((e) => app.toast(String(e), 'error'));
}

/** Resizes without saving, as dragging does this many times a second. */
export function resizePanel(side: PanelSide, width: number) {
  panelPref(side).width = clamp(side, width);
}

export function resetPanelWidth(side: PanelSide) {
  resizePanel(side, DEFAULT_PANEL_WIDTH[side]);
  savePanels();
}

export function togglePanel(side: PanelSide) {
  if (side === 'right' && narrow.on) {
    narrow.shown = !panelVisible(side);
    if (!narrow.shown || panelPref(side).visible) return;
  }
  panelPref(side).visible = !panelPref(side).visible;
  savePanels();
}

/** Brings back a hidden panel when something is about to happen in it. */
export function showPanel(side: PanelSide) {
  if (!panelVisible(side)) togglePanel(side);
}
