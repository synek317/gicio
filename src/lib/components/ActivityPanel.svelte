<script lang="ts">
  import { revealDiscussion } from '../actions';
  import { api } from '../api';
  import { effortApplies } from '../backend-form';
  import { retryOf } from '../retry';
  import { app } from '../state.svelte';
  import type { JobInfo, JobKind } from '../types';
  import JobLog from './JobLog.svelte';

  // The one AI item of the status bar: which AI this review uses and whether it is working. It opens
  // what the AI is doing and has done, with the way to change the AI, instead of taking room in the
  // discussions.
  const b = $derived(app.snap?.backend);
  const aiText = $derived(b ? `${b.engine.kind}${b.model ? ` · ${b.model}` : ''}${b.effort && effortApplies(b.engine.kind, b.model ?? '') ? ` · ${b.effort}` : ''}` : '');
  const instructions = $derived(app.snap?.instructions.length ?? 0);
  const active = $derived(app.jobs.filter((j) => j.status === 'running' || j.status === 'queued'));
  const recent = $derived(app.jobs.filter((j) => j.status !== 'running' && j.status !== 'queued').slice(-8).reverse());
  let show = $state(false);
  let open = $state<Record<string, boolean>>({});
  const icon: Record<JobKind, string> = { ask: '💬', plan: '🗺', chat: '🗨', summary: '📝', review: '✉️', aiReview: '🔎', intentCheck: '🎯', fix: '🛠', commit: '✔', tool: '⚙', command: '▶' };

  function stop(j: JobInfo) {
    api.cancelJob(j.id).catch((e) => app.fail(e));
  }

  function openJob(j: JobInfo) {
    const t = app.snap?.discussions.find((t) => t.id === j.discussion);
    if (t) {
      revealDiscussion(t);
      show = false;
    } else open[j.id] = !open[j.id];
  }
</script>

{#if !app.aiOn && !active.length && !recent.length}
  <button class="ghost small" onclick={() => (app.reviewSettingsOpen = true)} title="This review runs without AI; choose one to turn it on">No AI ▾</button>
{:else}
  <span class="menu-anchor">
    <button class="ghost small" class:busy={active.length} onclick={() => (show = !show)} title="The AI of this review: what it is doing and has done, and how to change it">
      {#if active.length}<span class="spinner"></span> AI: {active.length} working{:else if app.aiOn}AI: {aiText}{:else}No AI{/if} ▾
    </button>
    {#if show}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="pop-bg" onclick={() => (show = false)}></div>
      <section class="activity-pop">
        <div class="row ai-current">
          {#if app.aiOn}<span><strong>{aiText}</strong> <span class="muted">· {instructions} project instruction file{instructions === 1 ? '' : 's'}</span></span>{:else}<span class="muted">This review runs without AI.</span>{/if}
          <span class="spacer"></span>
          <button class="small" onclick={() => ((show = false), (app.reviewSettingsOpen = true))} title="Change AI, model and reasoning; see project instructions (review settings)">{app.aiOn ? 'Change…' : 'Turn on…'}</button>
        </div>
        {#each active as j (j.id)}
          <div class="job">
            <div class="row">
              <span>{icon[j.kind]}</span>
              <button class="link job-title" onclick={() => openJob(j)} title={j.title}>{j.title}</button>
              <span class="badge">{j.status === 'queued' ? 'waiting' : 'working'}</span>
              <button class="small danger" onclick={() => stop(j)}>Stop</button>
            </div>
            {#if j.status === 'running'}<JobLog job={j} compact />{/if}
          </div>
        {/each}
        {#if recent.length}
          <h4 class="muted">Finished</h4>
          {#each recent as j (j.id)}
            <div class="job">
              <div class="row">
                <span>{icon[j.kind]}</span>
                <button class="link job-title" onclick={() => openJob(j)} title={j.title}>{j.title}</button>
                <button class="ghost small" onclick={() => (open[j.id] = !open[j.id])} title="Show what the AI did">log</button>
                <span class="badge st-{j.status}">{j.status}</span>
                {#if retryOf(j, app.jobs)}{@const retry = retryOf(j, app.jobs)!}<button class="small" onclick={() => ((show = false), retry())} title="Run this step again, with the current AI and model (change them first with Change…)">Retry</button>{/if}
              </div>
              {#if open[j.id]}<JobLog job={j} lines={14} />{/if}
            </div>
          {/each}
        {/if}
      </section>
    {/if}
  </span>
{/if}
