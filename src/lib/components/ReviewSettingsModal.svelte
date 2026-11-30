<script lang="ts">
  import { plan, run } from '../actions';
  import { api } from '../api';
  import { settings } from '../app-settings.svelte';
  import { fromBackend, toBackend, type BackendForm } from '../backend-form';
  import { openReview } from '../open-review';
  import { baseOf, optionsOf, stageOf, type StartOptions } from '../start-options';
  import { app } from '../state.svelte';
  import { sameStepCount, stepCountReady } from '../step-count';
  import ReviewOptions from './ReviewOptions.svelte';

  let { close }: { close: () => void } = $props();
  const snap = app.snap!;
  const initial = optionsOf(snap);
  let options = $state<StartOptions>({ ...initial });
  let form = $state<BackendForm>(fromBackend(snap.backend));
  let asDefault = $state(false);
  let busy = $state(false);
  const stepsChanged = $derived(initial.order === 'ai' && options.order === 'ai' && !sameStepCount(options.steps, initial.steps));
  const splitChanged = $derived(options.order === 'files' && options.split !== initial.split);
  /** Turning the AI off keeps the steps it already planned, unless another split is picked. */
  const keepsAiPlan = $derived(form.kind === 'none' && initial.order === 'ai' && !splitChanged);
  const rebuild = $derived(!keepsAiPlan && (options.order !== initial.order || stepsChanged || splitChanged));

  /** Applies only what changed: another base reopens the review, the rest is switched in place. */
  async function apply() {
    busy = true;
    try {
      if (asDefault) await settings.save({ ...settings.value, start: $state.snapshot(options), defaultBackend: $state.snapshot(form) });
      if (baseOf(options) !== baseOf(initial)) {
        await openReview(snap.repo, options, form);
      } else {
        if (JSON.stringify(toBackend(form)) !== JSON.stringify(snap.backend)) await run(api.setBackend(toBackend(form)));
        if (stageOf(options) !== snap.stageMode) await run(api.setStageMode(stageOf(options)));
        if (!!options.ignoreWhitespace !== snap.diffOptions.ignoreWhitespace) await run(api.setDiffOptions({ ignoreWhitespace: !!options.ignoreWhitespace }));
        if (rebuild) {
          if (options.order === 'ai') plan(false, $state.snapshot(options.steps));
          else await run(api.planByFiles(options.split));
        }
      }
      close();
    } catch (e) {
      app.toast(String(e), 'error');
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && close()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal settings" onclick={(e) => e.stopPropagation()}>
    <h2>Review settings</h2>
    <p class="muted small"><code>{snap.repo}</code></p>
    <div class="settings-body">
      <div class="form-rows">
        <ReviewOptions bind:options bind:form repo={snap.repo} idPrefix="review" stageWarning={false} />
        {#if form.kind !== 'none'}
          <div class="form-row">
            <span class="form-key">Project instructions</span>
            <div class="form-val">
              {#if snap.instructions.length}
                <ul class="instr">
                  {#each snap.instructions as f}
                    <li><code>{f.path}</code>{#if f.skill} <span class="muted">skill “{f.skill[0]}”</span>{/if} <span class="badge">{f.native ? 'read by the CLI itself' : 'added to prompts by gicio'}</span></li>
                  {/each}
                </ul>
              {:else}
                <span class="muted small">None found (CLAUDE.md, AGENTS.md, .github/copilot-instructions.md, .cursor/rules, skills…).</span>
              {/if}
            </div>
          </div>
        {/if}
      </div>
      {#if baseOf(options) !== baseOf(initial)}
        <p class="warn-text small">A different base opens a separate review (your progress on this one is kept and comes back when you switch back).</p>
      {/if}
      {#if keepsAiPlan}
        <p class="muted small">The steps the AI already planned stay. Pick a split per directory or library to rebuild them without AI.</p>
      {:else if splitChanged && baseOf(options) === baseOf(initial)}
        <p class="warn-text small">A different split rebuilds the steps. Your marks are kept.</p>
      {/if}
      {#if stepsChanged && baseOf(options) === baseOf(initial)}
        <p class="warn-text small">A different number of steps re-plans all steps with AI. Your marks are kept.</p>
      {/if}
      {#if stageOf(options) === 'index' && snap.stageMode !== 'index'}
        <p class="warn-text small">Everything currently staged will be unstaged, then accepted lines are staged.</p>
      {/if}
    </div>
    <footer class="row">
      <label class="toggle"><input type="checkbox" bind:checked={asDefault} /> Also use as defaults for new reviews</label>
      <span class="spacer"></span>
      <button onclick={close}>Cancel</button>
      <button class="primary" disabled={busy || (options.scope === 'since' && !options.base) || (options.order === 'ai' && form.kind !== 'none' && !stepCountReady(options.steps))} onclick={apply}>Apply</button>
    </footer>
  </div>
</div>
