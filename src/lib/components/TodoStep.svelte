<script lang="ts">
  import { go } from '../actions';
  import { app } from '../state.svelte';
  import { TODO_KINDS } from '../todo';

  /** The last step: everything still waiting for a decision, wherever it came from. */
  let { label }: { label: string } = $props();

  const active = $derived(app.view?.kind === 'todo');
  const lines = $derived(app.overall.deferred);
  const done = $derived(!app.hasTodo);
  const parts = $derived([
    ...TODO_KINDS.map(({ kind, label }) => [app.todo.filter((i) => i.kind === kind).length, label] as const).filter(([n]) => n > 0).map(([n, l]) => `${n} ${l.toLowerCase()}`),
    ...(lines ? [`${lines} line(s) put off`] : []),
  ]);
</script>

<li class="qrow">
  <button class="qitem later-step" class:done class:deferred={!done} class:active onclick={() => go({ kind: 'todo' })} title="Everything still waiting for a decision: AI changes, unresolved conversations, lines left for later, findings, unmet requirements">
    <span class="qicon">{done ? '✓' : '⏸'}</span>
    <span class="qtext">
      <span class="qtitle">{label}. To do</span>
      {#if !done}<span class="qmeta">{parts.join(' · ')}</span>{/if}
    </span>
    {#if done}<span class="stamp">Done</span>{/if}
  </button>
</li>
