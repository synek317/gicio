<script lang="ts">
  import { revealLine, run } from '../actions';
  import { api } from '../api';
  import { renderMarkdown } from '../markdown';
  import { showPanel } from '../panels.svelte';
  import { app } from '../state.svelte';
  import type { Finding } from '../types';

  let { finding: f, compact = false }: { finding: Finding; compact?: boolean } = $props();
  let open = $state(false);
  /** A change the task did not ask for: fixing it means undoing it. */
  const beyondTask = $derived(f.source === 'intent');
  /** Text written by the AI, as opposed to the output of a tool. */
  const prose = $derived(f.source === 'ai' || beyondTask);

  function discuss() {
    app.composer = { anchor: { path: f.path, side: f.side, start: f.line, end: Math.max(f.line, f.endLine) }, chunk: app.view?.kind === 'chunk' ? app.view.id : null };
    app.composerDraft = `${f.title}${f.detail ? `\n\n${f.detail}` : ''}`;
    showPanel('right');
    app.rightTab = 'conversations';
  }
</script>

<div class="finding sev-{f.severity} st-{f.status}">
  <div class="row">
    <span class="sev">{f.severity === 'error' ? '⛔' : f.severity === 'warning' ? '⚠️' : 'ℹ️'}</span>
    <strong class="ftitle">{f.title}</strong>
    <span class="badge">{beyondTask ? 'beyond the description' : f.source}</span>
    {#if f.status !== 'open'}<span class="badge st-{f.status}">{f.status}</span>{/if}
    {#if f.outdated}<span class="badge outdated" title="The code this finding was about has changed or been removed">outdated</span>{/if}
  </div>
  {#if !compact}
    <button class="link small" onclick={() => revealLine(f.path, f.side, f.line)}>{f.path}:{f.side === 'old' ? '−' : ''}{f.line}{f.endLine > f.line ? `–${f.endLine}` : ''}</button>
  {/if}
  {#if f.detail}
    {#if compact || open}
      <div class="md fdetail" class:mono-detail={!prose}>{#if !prose}<pre>{f.detail}</pre>{:else}{@html renderMarkdown(f.detail)}{/if}</div>
    {:else}
      <button class="link small" onclick={() => (open = true)}>details</button>
    {/if}
  {/if}
  {#if f.status === 'open'}
    <div class="row">
      {#if app.aiOn}<button class="small primary" onclick={() => run(api.fixFindings([f.id]))} title={beyondTask ? 'Queue an AI job to undo this change; what it does lands as a step at the end of the queue' : 'Queue an AI fix; the change lands as a step at the end of the queue'}>{beyondTask ? 'Undo it' : 'Fix'}</button>{/if}
      <button class="small" onclick={discuss}>Discuss</button>
      <button class="small ghost" onclick={() => run(api.setFindingsStatus([f.id], 'dismissed'))}>Dismiss</button>
    </div>
  {:else if f.status === 'dismissed' || f.status === 'fixed'}
    <button class="small ghost" onclick={() => run(api.setFindingsStatus([f.id], 'open'))}>Reopen</button>
  {/if}
</div>
