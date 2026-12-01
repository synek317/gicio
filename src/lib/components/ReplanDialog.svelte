<script lang="ts">
  import { replanSteps } from '../replan';
  import { app } from '../state.svelte';
  import { stepCountReady } from '../step-count';
  import type { FileSplit, StepCount } from '../types';
  import StepsPicker from './StepsPicker.svelte';

  /** Splits the review into steps again, in the middle of it: marks belong to lines and conversations
   *  to code, so both stay; only the steps around them change. */
  let { close }: { close: () => void } = $props();
  const snap = app.snap!;
  let order = $state<'ai' | 'files'>(snap.plannedByAi && app.aiOn ? 'ai' : 'files');
  let steps = $state<StepCount>(snap.stepCount);
  let split = $state<FileSplit>(snap.fileSplit);
  let onlyNotStarted = $state(false);
  const ready = $derived(!snap.planning && (order === 'files' || stepCountReady(steps)));

  function apply() {
    if (!ready) return;
    replanSteps({ order, steps: $state.snapshot(steps), split, onlyNotStarted: order === 'ai' && onlyNotStarted });
    close();
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && close()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal replan-dialog" onclick={(e) => e.stopPropagation()}>
    <h2>Re-plan steps</h2>
    <p class="muted small">Splits the change into steps again. Your marks (accepted, later, pending) stay on their lines, and conversations move with their code to the step that holds it now. Code is not touched.</p>
    <div class="form-rows">
      <div class="form-row">
        <span class="form-key">Steps</span>
        <div class="form-val">
          <StepsPicker bind:order bind:steps bind:split noAi={!app.aiOn} />
          {#if order === 'ai'}
            <label class="toggle"><input type="checkbox" bind:checked={onlyNotStarted} /> Only steps I have not started <span class="muted small">(no marks, no conversations)</span></label>
          {/if}
        </div>
      </div>
    </div>
    {#if snap.planning}<p class="warn-text small">The AI is still planning; wait for it to finish first.</p>{/if}
    <footer class="row">
      <span class="spacer"></span>
      <button onclick={close}>Cancel</button>
      <button class="primary" disabled={!ready} onclick={apply}>Re-plan</button>
    </footer>
  </div>
</div>
