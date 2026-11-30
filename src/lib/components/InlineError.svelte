<script lang="ts">
  import type { AppError } from '../app-error';
  import ErrorDetails from './ErrorDetails.svelte';

  // A failure shown in place (a dialog, the start screen): what gicio was doing, the root cause,
  // and the rest on request. The parent gives it its frame and color.
  let { error }: { error: AppError } = $props();
  let open = $state(false);
</script>

<div class="inline-error">
  <span>{error.headline}</span>
  {#if error.root && !open}<span class="cause">{error.root}</span>{/if}
  {#if error.hasDetails}<button class="ghost small toggle" onclick={() => (open = !open)} aria-expanded={open}>{open ? 'Less' : 'Details'}</button>{/if}
  {#if open}<ErrorDetails {error} />{/if}
</div>

<style>
  .inline-error { display: flex; flex-direction: column; align-items: flex-start; gap: 2px; white-space: pre-wrap; word-break: break-word; }
  .cause { font-size: 12px; }
  .toggle { margin-top: 2px; }
  .inline-error :global(.error-details) { align-self: stretch; }
</style>
