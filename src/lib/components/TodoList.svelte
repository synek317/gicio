<script lang="ts">
  import { touchesCSharp, touchesRust } from '../project-tools';
  import { reviewWithAi, runTool } from '../review-actions';
  import { app } from '../state.svelte';
  import { TODO_KINDS } from '../todo';
  import { aiCount, dismissFindings, handToAi } from '../todo-actions';
  import AiConclusionsCard from './AiConclusionsCard.svelte';
  import FindingCard from './FindingCard.svelte';
  import RequirementCard from './RequirementCard.svelte';
  import TodoChange from './TodoChange.svelte';
  import TodoThread from './TodoThread.svelte';

  /** Everything waiting for a decision, in one list, with a filter by where it came from. */
  const kinds = $derived(TODO_KINDS.map((k) => ({ ...k, n: app.todo.filter((i) => i.kind === k.kind).length })).filter((k) => k.n > 0));
  const shown = $derived(app.todoFilter ? app.todo.filter((i) => i.kind === app.todoFilter) : app.todo);
  const forAi = $derived(aiCount(shown));
  const openFindings = $derived(shown.filter((i) => i.kind === 'finding' && i.finding.status === 'open').length);
  const csharp = $derived(touchesCSharp(app.snap?.files ?? []));
  const rust = $derived(touchesRust(app.snap?.files ?? []) || !csharp);
  const checking = $derived(app.jobs.some((j) => (j.kind === 'aiReview' || j.kind === 'intentCheck' || j.kind === 'tool') && j.status === 'running'));

  $effect(() => {
    if (app.todoFilter && !kinds.some((k) => k.kind === app.todoFilter)) app.todoFilter = null;
  });
  $effect(() => {
    const id = app.todoFocus;
    if (id) document.getElementById(`todo-${id}`)?.scrollIntoView({ block: 'nearest' });
  });
</script>

<div class="todo-list">
  <AiConclusionsCard />
  {#if kinds.length > 1}
    <div class="seg todo-filter">
      <button class:active={!app.todoFilter} onclick={() => (app.todoFilter = null)}>All <span class="muted">{app.todo.length}</span></button>
      {#each kinds as k (k.kind)}
        <button class:active={app.todoFilter === k.kind} onclick={() => (app.todoFilter = k.kind)}>{k.label} <span class="muted">{k.n}</span></button>
      {/each}
    </div>
  {/if}
  {#if shown.length}
    <div class="row wrap">
      {#if forAi && app.aiOn}<button class="primary small" onclick={() => handToAi(shown)} title="Fix the findings, answer the conversations left for later and implement what the description still needs, as AI jobs; their changes land as steps at the end">Let the AI handle {forAi === shown.length ? 'them' : `${forAi} of them`}</button>{/if}
      {#if openFindings}<button class="ghost small" onclick={() => dismissFindings(shown)}>Dismiss {openFindings === 1 ? 'the finding' : `all ${openFindings} findings`}</button>{/if}
      <span class="muted small todo-hint">Space goes through them one by one.</span>
    </div>
  {/if}
  {#each shown as i (i.id)}
    <div id="todo-{i.id}" class="card todo-item" class:focused={app.todoFocus === i.id}>
      {#if i.kind === 'change'}<TodoChange change={i.change} />
      {:else if i.kind === 'thread'}<TodoThread thread={i.thread} />
      {:else if i.kind === 'finding'}<FindingCard finding={i.finding} />
      {:else}<RequirementCard requirement={i.requirement} />{/if}
    </div>
  {/each}
  <div class="row wrap todo-sources">
    <span class="muted small">Look for more:</span>
    {#if app.aiOn}<button class="ghost small" onclick={() => reviewWithAi({ kind: 'all' })}>AI review of everything</button>{/if}
    {#if rust}<button class="ghost small" onclick={() => runTool('clippy')}>cargo clippy</button>{/if}
    {#if csharp}<button class="ghost small" onclick={() => runTool('dotnetBuild')}>dotnet build</button>{/if}
    {#if checking}<span class="spinner"></span>{/if}
  </div>
</div>
