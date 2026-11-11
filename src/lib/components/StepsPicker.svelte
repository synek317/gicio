<script lang="ts">
  import { MAX_STEP_WISH, STEP_PRESETS } from '../step-count';
  import type { StepCount } from '../types';

  /** How the review is split: AI-planned steps of a size (or as the reviewer describes it), or file by file. */
  let { order = $bindable(), steps = $bindable() }: { order: 'ai' | 'files'; steps: StepCount } = $props();
  /** What was typed, so it comes back after trying a preset. */
  let lastWish = $state(steps.kind === 'custom' ? steps.wish : '');
  const custom = $derived(order === 'ai' && steps.kind === 'custom');

  function preset(kind: (typeof STEP_PRESETS)[number]['kind']) {
    order = 'ai';
    steps = { kind };
  }

  function typed(wish: string) {
    lastWish = wish;
    steps = { kind: 'custom', wish };
  }
</script>

<div class="steps-picker" role="group" aria-label="Review steps">
  <div class="seg">
    {#each STEP_PRESETS as p (p.kind)}
      <button class:active={order === 'ai' && steps.kind === p.kind} title="Planned by the AI: {p.hint.toLowerCase()}" onclick={() => preset(p.kind)}>{p.label}</button>
    {/each}
    <button class:active={custom} title="Planned by the AI, as you describe it in your own words" onclick={() => ((order = 'ai'), typed(lastWish))}>Custom…</button>
    <button class:active={order === 'files'} title="No planning: the files one after another" onclick={() => (order = 'files')}>File by file</button>
  </div>
  {#if custom}
    <!-- svelte-ignore a11y_autofocus -->
    <input type="text" maxlength={MAX_STEP_WISH} spellcheck="false" autofocus placeholder="e.g. “10 steps”" aria-label="Number or size of steps in your own words" value={lastWish} oninput={(e) => typed(e.currentTarget.value)} />
  {/if}
</div>
