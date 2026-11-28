<script lang="ts">
  import { choiceLabel, THEMES, resolveTheme, type ThemeChoice, type ThemeDef } from '../themes/catalog';

  /** A card per theme with a small preview of its colours; "System" shows light and dark halves. */
  let { value = $bindable() }: { value: ThemeChoice } = $props();

  const choices: ThemeChoice[] = ['system', ...THEMES.map((t) => t.id)];
  const sides = (c: ThemeChoice): ThemeDef[] => (c === 'system' ? [resolveTheme(c, false), resolveTheme(c, true)] : [resolveTheme(c, false)]);
</script>

<div class="theme-grid" role="radiogroup" aria-label="Theme">
  {#each choices as c (c)}
    <button class="theme-card" class:active={value === c} role="radio" aria-checked={value === c} onclick={() => (value = c)}>
      <span class="theme-swatch">
        {#each sides(c) as t (t.id)}
          <span class="theme-side" style="background:{t.vars['--bg']};font-family:{t.font ?? 'inherit'}">
            <span class="theme-bar" style="background:{t.vars['--bg2']};border-color:{t.vars['--border']}"><i style="background:{t.vars['--accent']}"></i></span>
            <span class="theme-line" style="background:{t.vars['--del-bg']}"><i style="background:{t.vars['--err']}"></i><i style="background:{t.vars['--fg']};width:30%"></i></span>
            <span class="theme-line" style="background:{t.vars['--add-bg']}"><i style="background:{t.vars['--ok']}"></i><i style="background:{t.vars['--ai']};width:20%"></i><i style="background:{t.vars['--fg']};width:25%"></i></span>
            <span class="theme-line"><i style="background:{t.vars['--muted']};width:45%"></i></span>
          </span>
        {/each}
      </span>
      <span class="theme-name">{choiceLabel(c)}</span>
    </button>
  {/each}
</div>
