<script lang="ts">
  import type { KeptStatus } from '../kept-check.svelte';

  // Next to Start review: what was chosen about the reviews already kept of the same thing, or that
  // some are kept and nothing was chosen yet, with a way to choose (again).
  let { status, choose }: { status: KeptStatus | null; choose: () => void } = $props();

  const n = $derived(status?.reviews.length ?? 0);
</script>

{#if status?.how && !status.how.resume && (status.replaced || n)}
  <span class="kept-hint muted">
    {#if status.replaced}New review; the kept ones are deleted{:else}New review; {n === 1 ? 'the kept one stays' : `${n} kept ones stay`}{/if}
    {#if !status.replaced}<button class="link" onclick={choose}>Change</button>{/if}
  </span>
{:else if status && !status.how && n}
  <span class="kept-hint muted">{n === 1 ? 'A kept review' : `${n} kept reviews`} of this <button class="link" onclick={choose}>Choose…</button></span>
{/if}

<style>
  .kept-hint { font-size: 12px; white-space: nowrap; display: inline-flex; gap: 6px; align-items: baseline; }
</style>
