<script lang="ts">
  import { formatDuration, KIND_LABEL, type ActivityEntry } from '../activity-log.svelte';

  let { entry, now, focused = false }: { entry: ActivityEntry; now: number; focused?: boolean } = $props();
  let open = $state(false);
  let pre: HTMLElement | undefined = $state();
  let item: HTMLElement | undefined = $state();

  // The run an error pointed at: expanded and in view.
  $effect(() => {
    if (!focused) return;
    open = true;
    item?.scrollIntoView({ block: 'nearest' });
  });

  const phase = $derived(entry.outcome.state);
  const took = $derived(formatDuration((entry.ended ?? now) - entry.started));
  const at = $derived(new Date(entry.started).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' }));
  const status = $derived(entry.outcome.state === 'failed' ? entry.outcome.reason : phase === 'interrupted' ? 'stopped' : phase === 'succeeded' ? 'done' : 'running');

  $effect(() => {
    void entry.output.length;
    if (pre && phase === 'running') pre.scrollTop = pre.scrollHeight;
  });
</script>

<li class="entry st-{phase}" class:focused bind:this={item}>
  <button class="head" onclick={() => (open = !open)} aria-expanded={open} title={entry.command}>
    <span class="mark">{#if phase === 'running'}<span class="spinner"></span>{:else if phase === 'succeeded'}✓{:else if phase === 'failed'}✕{:else}■{/if}</span>
    <span class="kind">{KIND_LABEL[entry.kind]}</span>
    <code class="cmd">{entry.command}</code>
    <span class="took">{took}</span>
  </button>
  {#if phase === 'running' && !open && entry.output.length}<div class="last">{entry.output.at(-1)}</div>{/if}
  {#if open}
    <div class="details">
      <div class="meta muted">Started {at} · {status}{#if entry.dir} · in <code>{entry.dir}</code>{/if}</div>
      <code class="full">{entry.command}</code>
      {#if entry.output.length}
        <pre bind:this={pre}>{#if entry.omittedLines}… {entry.omittedLines} earlier lines not kept
{/if}{entry.output.join('\n')}</pre>
      {:else}
        <div class="muted">{phase === 'running' ? 'No output yet.' : 'No output kept.'}</div>
      {/if}
    </div>
  {/if}
</li>

<style>
  .entry { border-bottom: 1px solid var(--border); }
  .entry.focused { box-shadow: inset 3px 0 0 var(--accent); background: var(--sel); }
  .head { display: flex; align-items: center; gap: 8px; width: 100%; padding: 5px 8px; border: none; border-radius: 0; background: none; text-align: left; }
  .head:hover:not(:disabled) { background: var(--bg2); }
  .mark { flex: none; width: 14px; text-align: center; font-size: 12px; }
  .st-succeeded .mark { color: var(--ok); }
  .st-failed .mark { color: var(--err); }
  .st-interrupted .mark { color: var(--muted); }
  .st-running .mark, .st-running .took { color: var(--ai); }
  .kind { flex: none; min-width: 52px; font-size: 11px; color: var(--muted); }
  .cmd { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font: 12px var(--mono); }
  .took { flex: none; font-size: 12px; font-variant-numeric: tabular-nums; color: var(--muted); }
  .st-failed .took { color: var(--err); }
  .last { padding: 0 8px 5px 82px; font: 11px/1.5 var(--mono); color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .details { display: flex; flex-direction: column; gap: 6px; padding: 2px 8px 10px 30px; font-size: 12px; }
  .full { font: 11px/1.5 var(--mono); white-space: pre-wrap; word-break: break-all; }
  .meta code { font: 11px var(--mono); }
  pre { margin: 0; max-height: 18em; overflow: auto; padding: 4px 6px; background: var(--bg2); border-radius: 4px; font: 11px/1.5 var(--mono); white-space: pre-wrap; word-break: break-word; }
</style>
