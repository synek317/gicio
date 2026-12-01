<script lang="ts">
  import { acceptChange, dismissChange, rejectChange } from '../change-actions';
  import type { AgentChange } from '../types';

  /** Keep, undo or leave as it is an AI change; once decided, what was decided. */
  let { change, small = false }: { change: AgentChange; small?: boolean } = $props();
  const decided: Record<Exclude<AgentChange['status'], 'pending'>, { css: string; title: string }> = {
    accepted: { css: 'st-resolved', title: 'Kept: the lines the AI wrote count as reviewed' },
    rejected: { css: 'outdated', title: 'Undone: the files went back to how they were before' },
    dismissed: { css: 'outdated', title: 'Left as it is: its lines are reviewed like the rest' },
  };
</script>

{#if change.status === 'pending'}
  <button class="primary-soft" class:small onclick={(e) => (e.stopPropagation(), acceptChange(change.id))} title="Keep it: the lines the AI wrote count as reviewed">✓ Accept</button>
  <button class="danger" class:small onclick={(e) => (e.stopPropagation(), rejectChange(change.id))} title="Undo it: the files go back to how they were before">✕ Reject</button>
  <button class="ghost" class:small onclick={(e) => (e.stopPropagation(), dismissChange(change.id))} title="Neither: take it off To do, leave the code as it is now and review its lines like the rest (e.g. an old change, edited since)">Dismiss</button>
{:else}
  <span class="badge {decided[change.status].css}" title={decided[change.status].title}>{change.status}</span>
{/if}
