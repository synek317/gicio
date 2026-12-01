<script lang="ts">
  import type { Progress } from '../progress';
  import { app } from '../state.svelte';
  import type { Chunk } from '../types';
  import ProgressBar from './ProgressBar.svelte';
  import StepMenu from './StepMenu.svelte';

  /** One line over the diff when the step list is hidden (or for a single file): what is on screen and
   *  how far along it is; for a step, its progress circle opens the menu of the whole step. */
  let { title, prog, chunk }: { title: string; prog: Progress; chunk?: Chunk } = $props();
</script>

<div class="step-bar">
  {#if chunk}<StepMenu {chunk} st={app.stepState(chunk)} p={prog} inline />{/if}
  <strong class="step-bar-title" {title}>{title}</strong>
  {#if prog.total}
    <ProgressBar p={prog} />
    <span class="muted" title="{prog.accepted} accepted · {prog.deferred} in To do · {prog.pending} pending">{prog.pending ? `${prog.pending} pending` : 'all reviewed'}</span>
  {/if}
  <span class="spacer"></span>
</div>
