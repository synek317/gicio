<script lang="ts">
  import { go, run } from '../actions';
  import { api } from '../api';
  import { needsWork } from '../intent-actions';
  import { renderMarkdown } from '../markdown';
  import { reviewWithAi } from '../review-actions';
  import { app } from '../state.svelte';
  import type { TodoKind } from '../todo';
  import type { Verdict } from '../types';
  import AiConclusionsCard from './AiConclusionsCard.svelte';
  import IntentField from './IntentField.svelte';
  import RequirementCard from './RequirementCard.svelte';

  /** What the change was supposed to do, and how far it does that. */
  const s = $derived(app.snap!);
  let editing = $state(false);
  let draft = $state('');
  let showDismissed = $state(false);

  const live = $derived(s.requirements.filter((r) => r.status !== 'dismissed'));
  const dismissed = $derived(s.requirements.filter((r) => r.status === 'dismissed'));
  const toDo = $derived(live.filter(needsWork));
  const beyond = $derived(s.findings.filter((f) => f.source === 'intent' && f.status === 'open').length);
  const count = (v: Verdict) => live.filter((r) => r.verdict === v).length;
  const reviewing = $derived(app.jobs.some((j) => j.kind === 'aiReview' && j.status === 'running'));

  function edit() {
    draft = s.intent?.text ?? '';
    editing = true;
  }

  function openTodo(kind: TodoKind) {
    app.todoFilter = kind;
    go({ kind: 'todo' });
  }

  async function save() {
    if (await run(api.setIntent(draft.trim() || null))) editing = false;
  }
</script>

<div class="threads-body task-panel">
  {#if editing || !s.intent}
    <div class="card">
      <label class="task-label" for="task-intent">Description: what should this change do?</label>
      <IntentField id="task-intent" bind:value={draft} />
      {#if s.intentChecked}<p class="warn-text small">Changing the text discards the result of the last check.</p>{/if}
      <div class="row">
        <button class="primary small" disabled={!draft.trim() && !s.intent} onclick={save}>Save</button>
        {#if editing}<button class="ghost small" onclick={() => (editing = false)}>Cancel</button>{/if}
      </div>
    </div>
  {:else}
    <div class="card">
      <div class="row">
        <strong class="task-label">Description</strong>
        {#if s.intent.source === 'commits'}<span class="badge" title="Taken from the commit messages of the change, which whoever made the change wrote. Replace it with the real task or issue if you have it.">from commit messages</span>{/if}
        <span class="spacer"></span>
        <button class="ghost small" onclick={edit}>Edit</button>
      </div>
      <div class="md task-text">{@html renderMarkdown(s.intent.text)}</div>
    </div>
  {/if}
  {#if !editing}
    <div class="row wrap">
      {#if s.intent}<button class:primary={!s.intentChecked || s.intentStale} class="small" disabled={s.checkingIntent} onclick={() => run(api.checkIntent())}>{s.intentChecked ? 'Check again' : 'Check the change against the description'}</button>{/if}
      <button class="small" onclick={() => reviewWithAi({ kind: 'all' })} title="Let the AI look for bugs and problems in the whole change; findings appear next to the code and in To do. For one step, use AI review under the step in the step list.">AI review of the whole change</button>
      {#if s.checkingIntent || reviewing}<span class="spinner"></span>{/if}
    </div>
    <AiConclusionsCard linkToTodo />
  {/if}

  {#if s.intentError}<div class="error small">{s.intentError}</div>{/if}
  {#if s.intentStale}<p class="warn-text small">The code changed after this check, so the results below may be out of date.</p>{/if}

  {#if s.intentChecked && !editing}
    {#if s.requirements.length}
      <div class="row wrap task-counts muted small">
        <span>{count('done')} done</span>
        {#if count('partial')}<span>· {count('partial')} partly</span>{/if}
        {#if count('missing')}<span>· {count('missing')} missing</span>{/if}
        {#if count('unclear')}<span>· {count('unclear')} cannot tell</span>{/if}
        <span class="spacer"></span>
        {#if toDo.length}<button class="link small" onclick={() => openTodo('requirement')}>{toDo.length} to deal with in To do</button>{/if}
      </div>
    {:else}
      <p class="muted small hint">The AI found nothing checkable in this description. A more specific one gives better results.</p>
    {/if}
    {#each live as r (r.id)}<RequirementCard requirement={r} readonly />{/each}
    {#if beyond}
      <button class="link small" onclick={() => openTodo('finding')}>{beyond} change{beyond === 1 ? '' : 's'} the description did not ask for, in To do</button>
    {/if}
    {#if dismissed.length}
      <button class="qhead toggle-head" onclick={() => (showDismissed = !showDismissed)}>{showDismissed ? '▾' : '▸'} Dismissed <span class="muted">({dismissed.length})</span></button>
      {#if showDismissed}
        {#each dismissed as r (r.id)}<RequirementCard requirement={r} readonly />{/each}
      {/if}
    {/if}
  {:else if !s.intent && !editing}
    <p class="muted small hint">With a description, the AI plans and reviews with the purpose of the change in mind, and it can check what is missing and what nobody asked for.</p>
  {/if}
</div>
