<script lang="ts">
  import { revealDiscussion, revealLine, run } from '../actions';
  import { api } from '../api';
  import { renderMarkdown } from '../markdown';
  import { applySuggestion } from '../review-actions';
  import { showPanel } from '../panels.svelte';
  import { app } from '../state.svelte';
  import type { Finding } from '../types';

  let { finding: f, compact = false }: { finding: Finding; compact?: boolean } = $props();
  let open = $state(false);
  /** A change the task did not ask for: fixing it means undoing it. */
  const beyondTask = $derived(f.source === 'intent');
  /** Text written by the AI, as opposed to the output of a tool. */
  const prose = $derived(f.source === 'ai' || beyondTask);
  /** Code the AI proposes for these lines, applied with one click while they are unchanged. */
  const suggested = $derived(f.suggestion != null && f.side === 'new' && f.status === 'open' && !f.outdated);

  /** The discussion the finding started. */
  const discussion = $derived(app.snap?.discussions.find((d) => d.finding?.id === f.id));

  function discuss() {
    if (discussion) return revealDiscussion(discussion);
    app.composer = { anchor: { path: f.path, side: f.side, start: f.line, end: Math.max(f.line, f.endLine) }, chunk: app.view?.kind === 'chunk' ? app.view.id : null };
    app.composerDraft = `${f.title}${f.detail ? `\n\n${f.detail}` : ''}`;
    showPanel('right');
  }
</script>

<div class="finding sev-{f.severity} st-{f.status}">
  <div class="row">
    <span class="sev">{f.severity === 'error' ? '⛔' : f.severity === 'warning' ? '⚠️' : 'ℹ️'}</span>
    <strong class="ftitle">{f.title}</strong>
    <span class="badge">{beyondTask ? 'beyond the description' : (f.command ?? f.source)}</span>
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
  {#if suggested}
    <div class="suggestion" title="What the AI suggests instead of these lines">
      {#if f.code}<pre class="sug-old">{f.code}</pre>{/if}
      {#if f.suggestion}<pre class="sug-new">{f.suggestion}</pre>{:else}<pre class="sug-new sug-empty">(delete these lines)</pre>{/if}
    </div>
  {/if}
  {#if f.status === 'open'}
    <div class="row">
      {#if suggested}<button class="small primary" onclick={() => applySuggestion(f)} title="Write the suggested code over these lines; like your own edit, it counts as accepted">Apply suggestion</button>{/if}
      {#if app.aiOn}<button class="small" class:primary={!suggested} onclick={() => run(api.fixFindings([f.id]))} title={beyondTask ? 'Queue an AI job to undo this change; what it does lands as a step at the end of the queue' : 'Queue an AI fix; the change lands as a step at the end of the queue'}>{beyondTask ? 'Undo it' : 'Fix'}</button>{/if}
      <button class="small" onclick={discuss} title={discussion ? 'Open the discussion of this finding' : 'Start a discussion about these lines'}>{discussion ? `Discussion #${app.discussionNo.get(discussion.id) ?? ''}` : 'Discuss'}</button>
      <button class="small ghost" onclick={() => run(api.setFindingsStatus([f.id], 'dismissed'))}>Dismiss</button>
    </div>
  {:else if f.status === 'dismissed' || f.status === 'fixed'}
    <button class="small ghost" onclick={() => run(api.setFindingsStatus([f.id], 'open'))}>Reopen</button>
  {/if}
</div>
