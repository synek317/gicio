<script lang="ts">
  import { autoPostsComments } from '../auto-post-comment';
  import { settings } from '../app-settings.svelte';
  import { otherSendKey } from '../platform';
  import { requestKind } from '../request-kind';
  import type { SendMode } from '../types';

  /** The send button of a discussion box with AI: the way picked last (↵) and, under its arrow, the
   *  other way (⌘↵ / Ctrl↵), either of which can be picked to stay on the button. `ask` is named by
   *  `start` ("Start discussion" for a new one, "Reply" in one); `note` leaves a comment. */
  let { start, disabled, busy, submit }: { start: string; disabled: boolean; busy: string | null; submit: (mode: SendMode) => void } = $props();

  let open = $state(false);
  let root: HTMLElement | undefined = $state();
  const mode = $derived(settings.value.prefs.sendMode);

  const options = $derived<{ mode: SendMode; label: string; hint: string }[]>([
    { mode: 'ask', label: start, hint: 'The AI answers now' },
    {
      mode: 'note',
      label: 'Leave comment',
      hint: autoPostsComments() ? `Posted to the ${requestKind()} right away; the AI answers later, from To do` : 'The AI answers later, from To do, with the other comments',
    },
  ]);
  const main = $derived(options.find((o) => o.mode === mode)!);

  function pick(m: SendMode) {
    open = false;
    if (m !== mode) settings.save({ ...settings.value, prefs: { ...settings.value.prefs, sendMode: m } });
  }

  /** A click anywhere else closes the menu (the box may sit in a moved popover, so no backdrop). */
  function outside(e: PointerEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }

  function key(e: KeyboardEvent) {
    if (open && e.key === 'Escape') {
      e.stopPropagation();
      open = false;
    }
  }
</script>

<svelte:window onpointerdown={outside} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="split-button" bind:this={root} onkeydown={key}>
  <button class="primary small split-main" onclick={() => submit(mode)} {disabled} title={busy ?? `${main.hint} (⇧↵ starts a new line)`}>{main.label} <kbd>↵</kbd></button>
  <button class="primary small split-arrow" onclick={() => (open = !open)} aria-haspopup="menu" aria-expanded={open} aria-label="Choose what the button and ↵ do" title="Choose what the button and ↵ do">▾</button>
  {#if open}
    <div class="menu split-menu" role="menu">
      {#each options as o (o.mode)}
        <button role="menuitemradio" aria-checked={o.mode === mode} onclick={() => pick(o.mode)}>
          <span class="split-check">{o.mode === mode ? '✓' : ''}</span>
          <span class="split-text"><span>{o.label}</span><span class="muted">{o.hint}</span></span>
          <kbd>{o.mode === mode ? '↵' : otherSendKey}</kbd>
        </button>
      {/each}
    </div>
  {/if}
</div>
