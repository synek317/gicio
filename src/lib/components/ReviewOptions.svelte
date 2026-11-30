<script lang="ts">
  import { api } from '../api';
  import type { BackendForm } from '../backend-form';
  import { pullRequestLabel } from '../pull-request-url';
  import type { StartOptions } from '../start-options';
  import BackendPicker from './BackendPicker.svelte';
  import StepsPicker from './StepsPicker.svelte';

  /** What to review, what happens to accepted lines, the AI and how the review is split, as rows of a
   *  form. Without AI only the split file by file is left. A pull request can be chosen only where
   *  its URL is bound (`prUrl`). */
  let {
    options = $bindable(),
    form = $bindable(),
    prUrl = $bindable(),
    repo = null,
    idPrefix = 'opt',
    stageWarning = true,
  }: {
    options: StartOptions;
    form: BackendForm;
    prUrl?: string;
    repo?: string | null;
    idPrefix?: string;
    /** Warn next to "Staged in git" that the index is emptied first; an open review warns itself, only
     *  when it is not staging in git yet. */
    stageWarning?: boolean;
  } = $props();
  const prLabel = $derived(prUrl ? pullRequestLabel(prUrl) : null);
  let refs = $state<string[]>([]);
  /** One-click bases; branches the repository does not have are left out once its refs are known. */
  const QUICK = ['main', 'master', 'origin/main', 'HEAD~1'];
  const quick = $derived(QUICK.filter((r) => r === 'HEAD~1' || !refs.length || refs.includes(r)));
  const uncommitted = $derived(options.scope === 'uncommitted');
  const noAi = $derived(form.kind === 'none');

  $effect(() => {
    if (noAi && options.order === 'ai') options.order = 'files';
  });

  $effect(() => {
    const r = repo;
    if (!r) return;
    api.listRefs(r).then((x) => (refs = x)).catch(() => (refs = []));
  });

  function since(base?: string) {
    options.scope = 'since';
    if (base) options.base = base;
  }
</script>

<div class="form-row">
  <span class="form-key">Changes</span>
  <div class="form-val">
    <label class="choice"><input type="radio" bind:group={options.scope} value="uncommitted" />
      <span><strong>Uncommitted only</strong> <span class="muted small">staged, unstaged and new files</span></span>
    </label>
    <div class="since-row">
      <label class="choice"><input type="radio" bind:group={options.scope} value="since" /><strong>Since</strong></label>
      <input class="base" bind:value={options.base} onfocus={() => since()} list="{idPrefix}-refs" spellcheck="false" placeholder="main" aria-label="Branch, tag or commit" title="Commits on top of it plus uncommitted changes, e.g. an AI's branch against main" />
      <datalist id="{idPrefix}-refs">{#each refs as r}<option value={r}></option>{/each}</datalist>
      {#each quick as r (r)}<button class="link" onclick={() => since(r)}>{r}</button>{/each}
    </div>
    {#if prUrl !== undefined}
      <div class="since-row">
        <label class="choice"><input type="radio" bind:group={options.scope} value="pr" /><strong>Pull request</strong></label>
        <input class="base pr-url" bind:value={prUrl} onfocus={() => (options.scope = 'pr')} spellcheck="false" placeholder="https://github.com/owner/repo/pull/123" aria-label="Pull request or merge request URL" title="A GitHub pull request or a GitLab merge request (also GitHub Enterprise and self-hosted GitLab). It is fetched with git into a review copy of its own, so your checkout stays as it is: from the clone in Repository (or a recent one) when it is a clone of the same project, else from a clone gicio makes itself in ~/.gicio. Your progress belongs to the request, whichever clone it is fetched with." />
        {#if prLabel}<span class="muted small">{prLabel}</span>{:else if prUrl.trim()}<span class="warn-text small">Not a pull or merge request URL</span>{/if}
      </div>
    {/if}
    <label class="toggle"><input type="checkbox" bind:checked={options.ignoreWhitespace} /> Ignore whitespace-only changes</label>
  </div>
</div>

<div class="form-row">
  <span class="form-key">Accepted changes</span>
  <div class="form-val">
    <div class="row stage-row">
      <div class="seg">
        <button class:active={!uncommitted || options.stage === 'memory'} title="Accepted lines are remembered by gicio only; your git index is not touched." onclick={() => (options.stage = 'memory')}>Remembered in gicio</button>
        <button
          class:active={uncommitted && options.stage === 'index'}
          disabled={!uncommitted}
          title={uncommitted ? 'Accepted lines (also parts of files) go to the git index and nothing else does, so you can commit exactly what you reviewed.' : 'Only for uncommitted changes.'}
          onclick={() => (options.stage = 'index')}>Staged in git</button>
      </div>
      {#if stageWarning && uncommitted && options.stage === 'index'}<span class="warn-text small">Everything staged now is unstaged first.</span>{/if}
    </div>
  </div>
</div>

<div class="form-row">
  <span class="form-key">AI</span>
  <div class="form-val"><BackendPicker bind:form /></div>
</div>

<div class="form-row">
  <span class="form-key">Steps</span>
  <div class="form-val"><StepsPicker bind:order={options.order} bind:steps={options.steps} bind:split={options.split} {noAi} /></div>
</div>
