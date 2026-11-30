<script lang="ts">
  import type { AppError } from '../app-error';
  import { activityLog } from '../activity-log.svelte';

  // The whole story of a failure: every cause, the program that failed (where, how it ended, what
  // it printed), a copy of it all and the way to its entry in the activity log.
  let { error }: { error: AppError } = $props();
  let copied = $state(false);

  const p = $derived(error.process);
  // The failed program's own line in the chain says no more than the Command section below.
  const causes = $derived(error.causes.filter((c) => !p || c !== `${p.command} failed (${p.reason})`));

  async function copy() {
    try {
      await navigator.clipboard.writeText(error.report());
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch {
      copied = false;
    }
  }
</script>

<div class="error-details">
  {#if causes.length}
    <div class="label">Because</div>
    <ol class="causes">{#each causes as c}<li>{c}</li>{/each}</ol>
  {/if}
  {#if p}
    <div class="label">Command</div>
    <code class="cmd">{p.command}</code>
    <div class="meta">{p.reason}{#if p.dir} · in <code>{p.dir}</code>{/if}</div>
    {#if p.output.length}<pre>{p.output.join('\n')}</pre>{/if}
  {/if}
  <div class="actions">
    <button class="ghost small" onclick={copy} title="Copy the error with all its details">{copied ? 'Copied' : 'Copy'}</button>
    {#if p}
      <button class="ghost small" disabled={!activityLog.has(p.activity)} onclick={() => activityLog.show(p.activity)} title={activityLog.has(p.activity) ? 'Open this run in the activity log' : 'This run is no longer in the activity log'}>Show in Activity</button>
    {/if}
  </div>
</div>

<style>
  .error-details { display: flex; flex-direction: column; gap: 4px; margin-top: 6px; font-size: 12px; color: var(--fg); }
  .label { font-size: 10px; font-weight: 600; text-transform: uppercase; color: var(--muted); margin-top: 2px; }
  .causes { margin: 0; padding-left: 18px; white-space: pre-wrap; word-break: break-word; }
  .cmd { font: 11px/1.5 var(--mono); white-space: pre-wrap; word-break: break-all; }
  .meta { color: var(--muted); }
  .meta code { font: 11px var(--mono); word-break: break-all; }
  pre { margin: 0; max-height: 14em; overflow: auto; padding: 4px 6px; background: var(--bg); border-radius: 4px; font: 11px/1.5 var(--mono); white-space: pre-wrap; word-break: break-word; }
  .actions { display: flex; gap: 6px; margin-top: 2px; }
</style>
