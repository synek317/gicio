<script lang="ts">
  import { go } from '../actions';
  import type { AgentChange } from '../types';
  import ChangeActions from './ChangeActions.svelte';

  /** An AI change to keep or undo. */
  let { change: c }: { change: AgentChange } = $props();
</script>

<div class="todo-change">
  <div class="row">
    <span class="sev">✎</span>
    <strong class="ftitle">{c.title}</strong>
    <span class="badge">AI change</span>
  </div>
  <span class="muted small">{c.by} · {c.files.join(', ')}</span>
  <div class="row">
    <button class="small" onclick={() => go({ kind: 'change', id: c.id })} title="Show only what this job changed">Show changes</button>
    <ChangeActions change={c} small />
  </div>
</div>
