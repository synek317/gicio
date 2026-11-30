<script lang="ts">
  import { activityLog, KIND_LABEL, type ActivityKind } from '../activity-log.svelte';
  import ActivityLogEntry from './ActivityLogEntry.svelte';

  // The activity log panel: running programs first, then the ones that ended, newest first.
  let only = $state<ActivityKind | null>(null);
  let now = $state(Date.now());

  $effect(() => {
    if (!activityLog.running.length) return;
    const t = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(t);
  });

  // Opened at one run: the filter must not hide it.
  $effect(() => {
    if (activityLog.focused !== null) only = null;
  });

  const kinds = $derived([...new Set(activityLog.entries.map((e) => e.kind))]);
  const shown = $derived.by(() => {
    const list = activityLog.entries.filter((e) => !only || e.kind === only);
    const running = list.filter((e) => e.outcome.state === 'running').reverse();
    const ended = list.filter((e) => e.outcome.state !== 'running').reverse();
    return [...running, ...ended];
  });
  const ended = $derived(activityLog.entries.length - activityLog.running.length);
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (activityLog.open = false)} />

<section class="activity-log" aria-label="Activity log">
  <header>
    <strong>Activity</strong>
    <span class="muted">{activityLog.running.length ? `${activityLog.running.length} running` : 'nothing running'}</span>
    <span class="spacer"></span>
    {#if kinds.length > 1}
      <button class="chip" class:on={!only} onclick={() => (only = null)}>All</button>
      {#each kinds as k}<button class="chip" class:on={only === k} onclick={() => (only = only === k ? null : k)}>{KIND_LABEL[k]}</button>{/each}
    {/if}
    <button class="ghost small" disabled={!ended} onclick={() => activityLog.clear()} title="Forget the programs that ended">Clear</button>
    <button class="ghost small" onclick={() => (activityLog.open = false)} title="Close (Esc)">✕</button>
  </header>
  {#if shown.length}
    <ul>{#each shown as entry (entry.id)}<ActivityLogEntry {entry} {now} focused={entry.id === activityLog.focused} />{/each}</ul>
  {:else}
    <p class="muted empty">Nothing ran in the background yet. AI calls, gh and glab, git fetches, slow git commands, cargo and dotnet show up here while they run.</p>
  {/if}
</section>

<style>
  .activity-log { position: fixed; right: 12px; bottom: 34px; z-index: 80; width: min(820px, calc(100vw - 24px)); max-height: min(560px, 75vh); display: flex; flex-direction: column; background: var(--bg); color: var(--fg); border: 1px solid var(--border); border-radius: 8px; box-shadow: 0 8px 28px rgba(0, 0, 0, 0.25); }
  header { display: flex; align-items: center; gap: 6px; padding: 8px 10px; border-bottom: 1px solid var(--border); font-size: 12px; }
  .chip.on { border-color: var(--accent); color: var(--accent); background: var(--sel); }
  ul { list-style: none; margin: 0; padding: 0; overflow: auto; }
  .empty { margin: 0; padding: 16px 12px; font-size: 12px; line-height: 1.5; }
</style>
