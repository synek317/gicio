import type { ThemeRegistrationResolved } from 'shiki';

export interface ScopeStyle { color?: string; fontStyle?: string }

/** Looks up what a TextMate theme gives a scope: the rule whose selector is the longest prefix of
 *  it wins. Descendant selectors ("a b") are ignored; this is for a rough match, not a grammar. */
export function scopeStyler(theme: ThemeRegistrationResolved): (scope: string) => ScopeStyle | null {
  const rules: { selector: string; style: ScopeStyle }[] = [];
  for (const s of theme.settings ?? []) {
    const scopes = typeof s.scope === 'string' ? s.scope.split(',') : (s.scope ?? []);
    const style: ScopeStyle = { color: s.settings?.foreground, fontStyle: s.settings?.fontStyle };
    if (!style.color && !style.fontStyle) continue;
    for (const raw of scopes) {
      const selector = raw.trim();
      if (selector && !selector.includes(' ')) rules.push({ selector, style });
    }
  }
  return (scope) => {
    let best: { selector: string; style: ScopeStyle } | null = null;
    for (const r of rules) {
      const hit = scope === r.selector || scope.startsWith(r.selector + '.');
      if (hit && (!best || r.selector.length >= best.selector.length)) best = r;
    }
    return best?.style ?? null;
  };
}
