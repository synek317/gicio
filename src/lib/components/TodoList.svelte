<script lang="ts">
  import { writeTodo } from '../discussion-target';
  import { app } from '../state.svelte';
  import { TODO_KINDS } from '../todo';
  import { aiCount, dismissFindings, handToAi } from '../todo-actions';
  import AiConclusionsCard from './AiConclusionsCard.svelte';
  import FindingCard from './FindingCard.svelte';
  import RequirementCard from './RequirementCard.svelte';
  import TodoChange from './TodoChange.svelte';
  import TodoDiscussion from './TodoDiscussion.svelte';

  /** Everything waiting for a decision, in one list, with a filter by where it came from. */
  const kinds = $derived(TODO_KINDS.map((k) => ({ ...k, n: app.todo.filter((i) => i.kind === k.kind).length })).filter((k) => k.n > 0));
  const shown = $derived(app.todoFilter ? app.todo.filter((i) => i.kind === app.todoFilter) : app.todo);
  const forAi = $derived(aiCount(shown));
  const openFindings = $derived(shown.filter((i) => i.kind === 'finding' && i.finding.status === 'open').length);
  const checking = $derived(app.jobs.some((j) => (j.kind === 'aiReview' || j.kind === 'intentCheck' || j.kind === 'tool' || j.kind === 'command') && j.status === 'running'));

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
  <div class="row wrap">
    <button class="small" onclick={writeTodo} title="A new item: write it in the box of the discussions panel, about the whole change">+ Add new</button>
    {#if shown.length}
      {#if forAi && app.aiOn}<button class="primary small" onclick={() => handToAi(shown)} title="Fix the findings, answer the comments the AI has not answered yet and implement what the description still needs, as AI jobs; their changes land as steps at the end">Let the AI handle {forAi === shown.length ? 'them' : `${forAi} of them`}</button>{/if}
      {#if openFindings}<button class="ghost small" onclick={() => dismissFindings(shown)}>Dismiss {openFindings === 1 ? 'the finding' : `all ${openFindings} findings`}</button>{/if}
      <span class="muted small todo-hint">Space goes through them one by one.</span>
    {/if}
  </div>
  {#each shown as i (i.id)}
    <div id="todo-{i.id}" class="card todo-item" class:focused={app.todoFocus === i.id}>
      {#if i.kind === 'change'}<TodoChange change={i.change} />
      {:else if i.kind === 'discussion'}<TodoDiscussion discussion={i.discussion} />
      {:else if i.kind === 'finding'}<FindingCard finding={i.finding} />
      {:else}<RequirementCard requirement={i.requirement} />{/if}
    </div>
  {/each}
  <!-- More is found with AI reviews and the linters in the Tools menu. -->
  {#if checking}<div class="row todo-sources muted small"><span class="spinner"></span> Looking for more…</div>{/if}
</div>
