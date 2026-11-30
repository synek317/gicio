/** The handful of colours a theme picks; the rest of the UI colours are derived from them (see `ui-vars.ts`). */
export interface Palette {
  scheme: 'light' | 'dark';
  bg: string;
  /** Panels, top and status bars. */
  bg2: string;
  /** Hover and active backgrounds. */
  bg3: string;
  fg: string;
  muted: string;
  border: string;
  accent: string;
  /** Text on an accent background (primary buttons). */
  accentFg: string;
  ok: string;
  warn: string;
  err: string;
  ai: string;
}

export const LIGHT: Palette = {
  scheme: 'light', bg: '#ffffff', bg2: '#f6f8fa', bg3: '#eef1f4', fg: '#1f2328', muted: '#656d76', border: '#d8dee4',
  accent: '#0969da', accentFg: '#ffffff', ok: '#1a7f37', warn: '#9a6700', err: '#cf222e', ai: '#8250df',
};

export const DARK: Palette = {
  scheme: 'dark', bg: '#0d1117', bg2: '#161b22', bg3: '#21262d', fg: '#e6edf3', muted: '#8d96a0', border: '#30363d',
  accent: '#2f81f7', accentFg: '#ffffff', ok: '#3fb950', warn: '#d29922', err: '#f85149', ai: '#a371f7',
};

export const ONE_LIGHT: Palette = {
  scheme: 'light', bg: '#fafafa', bg2: '#f0f0f1', bg3: '#e5e5e6', fg: '#2c2e35', muted: '#62656f', border: '#d4d4d7',
  accent: '#2f63d6', accentFg: '#ffffff', ok: '#367a35', warn: '#8a5d00', err: '#c13628', ai: '#9b239a',
};

export const GRUVBOX_LIGHT: Palette = {
  scheme: 'light', bg: '#fbf1c7', bg2: '#f2e5bc', bg3: '#ebdbb2', fg: '#3c3836', muted: '#665c54', border: '#d5c4a1',
  accent: '#076678', accentFg: '#fbf1c7', ok: '#5f5c0a', warn: '#8a5410', err: '#9d0006', ai: '#8f3f71',
};

export const SOLARIZED_LIGHT: Palette = {
  scheme: 'light', bg: '#fdf6e3', bg2: '#eee8d5', bg3: '#e4ddc8', fg: '#3d5058', muted: '#5f747b', border: '#d9d2bf',
  accent: '#1d6aa5', accentFg: '#fdf6e3', ok: '#5a6b00', warn: '#7f6200', err: '#b8261f', ai: '#5156a6',
};

export const SOLARIZED_DARK: Palette = {
  scheme: 'dark', bg: '#002b36', bg2: '#073642', bg3: '#0c4352', fg: '#c5cfcf', muted: '#8a9b9d', border: '#0f4b5b',
  accent: '#3a9ae0', accentFg: '#002b36', ok: '#9fb31a', warn: '#cfa01c', err: '#f2605b', ai: '#9196e6',
};

export const CATPPUCCIN_LATTE: Palette = {
  scheme: 'light', bg: '#eff1f5', bg2: '#e6e9ef', bg3: '#dce0e8', fg: '#4c4f69', muted: '#6c6f85', border: '#ccd0da',
  accent: '#1a5ae0', accentFg: '#eff1f5', ok: '#2e7a1e', warn: '#a85a06', err: '#c20d35', ai: '#7a2ee0',
};

export const CATPPUCCIN_MOCHA: Palette = {
  scheme: 'dark', bg: '#1e1e2e', bg2: '#181825', bg3: '#313244', fg: '#cdd6f4', muted: '#9399b2', border: '#45475a',
  accent: '#89b4fa', accentFg: '#1e1e2e', ok: '#a6e3a1', warn: '#f9e2af', err: '#f38ba8', ai: '#cba6f7',
};

export const DRACULA: Palette = {
  scheme: 'dark', bg: '#282a36', bg2: '#21222c', bg3: '#343746', fg: '#f8f8f2', muted: '#8b95c4', border: '#44475a',
  accent: '#bd93f9', accentFg: '#282a36', ok: '#50fa7b', warn: '#f1fa8c', err: '#ff5555', ai: '#ff79c6',
};

export const NORD: Palette = {
  scheme: 'dark', bg: '#2e3440', bg2: '#3b4252', bg3: '#434c5e', fg: '#e5e9f0', muted: '#9aa3b5', border: '#4c566a',
  accent: '#88c0d0', accentFg: '#2e3440', ok: '#a3be8c', warn: '#ebcb8b', err: '#e2858d', ai: '#c9a3c2',
};

export const MONOKAI: Palette = {
  scheme: 'dark', bg: '#272822', bg2: '#1e1f1c', bg3: '#3e3d32', fg: '#f8f8f2', muted: '#a59f85', border: '#49483e',
  accent: '#66d9ef', accentFg: '#272822', ok: '#a6e22e', warn: '#e6db74', err: '#f92672', ai: '#ae81ff',
};

export const GRUVBOX_DARK: Palette = {
  scheme: 'dark', bg: '#282828', bg2: '#1d2021', bg3: '#3c3836', fg: '#ebdbb2', muted: '#a89984', border: '#504945',
  accent: '#83a598', accentFg: '#282828', ok: '#b8bb26', warn: '#fabd2f', err: '#fb4934', ai: '#d3869b',
};

export const ONE_DARK: Palette = {
  scheme: 'dark', bg: '#282c34', bg2: '#21252b', bg3: '#2c313a', fg: '#c3c8d1', muted: '#8f949e', border: '#3e4451',
  accent: '#61afef', accentFg: '#282c34', ok: '#98c379', warn: '#e5c07b', err: '#e06c75', ai: '#c678dd',
};

export const TOKYO_NIGHT: Palette = {
  scheme: 'dark', bg: '#1a1b26', bg2: '#16161e', bg3: '#292e42', fg: '#c0caf5', muted: '#737aa2', border: '#2f3549',
  accent: '#7aa2f7', accentFg: '#1a1b26', ok: '#9ece6a', warn: '#e0af68', err: '#f7768e', ai: '#bb9af7',
};

/** Green phosphor on black. Removed lines stay red so a diff still reads at a glance. */
export const MATRIX: Palette = {
  scheme: 'dark', bg: '#000000', bg2: '#020d05', bg3: '#06210e', fg: '#00ff41', muted: '#1fa149', border: '#0b4019',
  accent: '#00ff41', accentFg: '#000000', ok: '#39ff14', warn: '#d4ff00', err: '#ff3b3b', ai: '#7dffb0',
};
