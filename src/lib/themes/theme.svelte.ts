import { settings } from '../app-settings.svelte';
import { resolveTheme, type ThemeChoice, type ThemeDef } from './catalog';

/** Where the last applied colours are kept, so `app.html` can paint them before the app loads. */
const CACHE = 'gicio.theme';
const DEFAULT_FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif";

const darkQuery = typeof window !== 'undefined' ? window.matchMedia('(prefers-color-scheme: dark)') : null;

/** The theme in use: the saved choice, or the one being tried in the settings window. */
class ThemeState {
  /** Shown while picking in the settings window; `null` when nothing is being tried. */
  preview = $state<ThemeChoice | null>(null);
  systemDark = $state(darkQuery?.matches ?? false);

  get choice(): ThemeChoice {
    return this.preview ?? settings.value.prefs.theme;
  }

  get current(): ThemeDef {
    return resolveTheme(this.choice, this.systemDark);
  }
}

export const theme = new ThemeState();

/** Saves a choice as the app's theme. */
export function chooseTheme(choice: ThemeChoice) {
  const next = $state.snapshot(settings.value);
  next.prefs.theme = choice;
  return settings.save(next);
}

function paint(t: ThemeDef) {
  const root = document.documentElement;
  const vars: Record<string, string> = { ...t.vars, '--ui-font': t.font ?? DEFAULT_FONT };
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v);
  root.style.colorScheme = t.scheme;
  root.dataset.theme = t.id;
  try {
    localStorage.setItem(CACHE, JSON.stringify({ id: t.id, scheme: t.scheme, vars }));
  } catch {
    /* private mode */
  }
}

/** Keeps the page painted in the current theme, following the system's light / dark switch. Until the
 *  settings are loaded the page keeps what `app.html` painted from the last run. */
export function applyTheme(): () => void {
  const onSystem = (e: MediaQueryListEvent) => (theme.systemDark = e.matches);
  darkQuery?.addEventListener('change', onSystem);
  const stop = $effect.root(() => {
    $effect(() => {
      if (settings.loaded) paint(theme.current);
    });
  });
  return () => {
    darkQuery?.removeEventListener('change', onSystem);
    stop();
  };
}
