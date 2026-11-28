<script lang="ts">
  import type { Progress } from '../progress';
  import ProgressBar from './ProgressBar.svelte';
  import StepActions from './StepActions.svelte';

  /** One line over the diff when the step list is hidden (or for a single file): what is on screen,
   *  how far along it is and, for a step, what can be done with it as a whole. */
  let { title, prog, chunkId }: { title: string; prog: Progress; chunkId?: string } = $props();
</script>

<div class="step-bar">
  <strong class="step-bar-title" {title}>{title}</strong>
  {#if prog.total}
    <ProgressBar p={prog} />
    <span class="muted" title="{prog.accepted} accepted · {prog.deferred} in To do · {prog.pending} pending">{prog.pending ? `${prog.pending} pending` : 'all reviewed'}</span>
  {/if}
  <span class="spacer"></span>
  {#if chunkId}<StepActions {chunkId} pending={prog.pending} small />{/if}
</div>
