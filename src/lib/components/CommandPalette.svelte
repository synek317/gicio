<script lang="ts">
  import { tick } from 'svelte';
  import { settings } from '../app-settings.svelte';
  import { commands, type Command } from '../commands';
  import { fuzzyScore } from '../fuzzy';
  import { prettyCombo } from '../keymap';
  import { MOUSE_HELP } from '../mouse-help';
  import { palette } from '../palette.svelte';
  import { theme } from '../themes/theme.svelte';

  /** Every command in one searchable list (⌘K / ⌘⇧P); as help (? / F1), only the keyboard shortcuts and
   *  what the mouse does. */
  let query = $state(palette.prefill);
  palette.prefill = '';
  let index = $state(0);
  let input: HTMLInputElement | undefined = $state();
  let list: HTMLElement | undefined = $state();
  const all = commands(settings.value.keybindings).filter((c) => !palette.keysOnly || c.group === 'Keyboard');

  const shown = $derived.by(() => {
    if (!query.trim()) return all;
    return all
      .map((c) => ({ c, score: fuzzyScore(query, `${c.group} ${c.label}`) }))
      .filter((x): x is { c: Command; score: number } => x.score !== null)
      .sort((a, b) => b.score - a.score)
      .map((x) => x.c);
  });

  $effect(() => {
    void query;
    index = 0;
  });
  $effect(() => {
    input?.focus();
  });
  // Theme entries show their theme while selected; leaving the palette restores the saved one.
  $effect(() => {
    theme.preview = shown[index]?.theme ?? null;
  });
  $effect(() => () => (theme.preview = null));

  function close() {
    palette.open = false;
    palette.keysOnly = false;
  }

  function choose(c: Command | undefined) {
    if (!c) return;
    // A theme is saved before the palette's preview ends, so the old theme never flashes back.
    if (c.theme) return void (c.run(), close());
    close();
    // Let the palette go away first, so what the command opens gets the focus.
    tick().then(c.run);
  }

  function move(delta: number) {
    if (!shown.length) return;
    index = (index + delta + shown.length) % shown.length;
    tick().then(() => list?.querySelector('.active')?.scrollIntoView({ block: 'nearest' }));
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') move(1);
    else if (e.key === 'ArrowUp') move(-1);
    else if (e.key === 'Enter') choose(shown[index]);
    else if (e.key === 'Escape') close();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg palette-bg" onclick={close}>
  <div class="palette" onclick={(e) => e.stopPropagation()}>
    <input bind:this={input} bind:value={query} onkeydown={onKey} placeholder={palette.keysOnly ? 'Type to find a shortcut…' : 'Type a command…'} spellcheck="false" />
    <ul bind:this={list}>
      {#each shown as c, i (c.id)}
        <li>
          <button class:active={i === index} onmousemove={() => (index = i)} onclick={() => choose(c)}>
            <span class="muted palette-group">{c.group}</span>
            <span class="palette-label">{c.label}</span>
            {#each c.keys?.slice(0, 1) ?? [] as k}<kbd>{prettyCombo(k)}</kbd>{/each}
          </button>
        </li>
      {:else}
        <li class="muted palette-none">No command matches.</li>
      {/each}
    </ul>
    {#if palette.keysOnly}
      <table class="palette-mouse muted small">
        <tbody>{#each MOUSE_HELP as [k, d]}<tr><td><kbd>{k}</kbd></td><td>{d}</td></tr>{/each}</tbody>
      </table>
      <p class="muted small palette-note">Change shortcuts in Settings → Shortcuts.</p>
    {/if}
  </div>
</div>
