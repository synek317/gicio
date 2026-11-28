<script lang="ts">
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { api, inTauri } from '../api';
  import { defaultSettings, settings } from '../app-settings.svelte';
  import type { BackendForm } from '../backend-form';
  import { openPullRequest } from '../open-pull-request';
  import { openReview } from '../open-review';
  import { pullRequestLabel } from '../pull-request-url';
  import { loadRecent, saveRecent } from '../settings';
  import { takeStartDraft } from '../start-draft';
  import type { StartOptions } from '../start-options';
  import { stepCountReady } from '../step-count';
  const isMac = typeof navigator !== 'undefined' && /Mac/.test(navigator.platform);
  import IntentField from './IntentField.svelte';
  import ReviewOptions from './ReviewOptions.svelte';

  /** Set when a review was started over: its choices come back, so only what should differ needs changing. */
  const draft = takeStartDraft();
  const recent = $state(loadRecent());
  if (draft?.repo) recent.repo = draft.repo;
  let options = $state<StartOptions>({ aiReview: true, ...(draft?.options ?? settings.value.start) });
  /** Like the description, belongs to one review only. */
  let prUrl = $state(draft?.pullRequest ?? '');
  const isPr = $derived(options.scope === 'pr');
  /** Belongs to this one review, so unlike the options it is never remembered as a default. */
  let intent = $state(draft?.intent ?? '');
  let form = $state<BackendForm>({ ...(draft?.form ?? settings.value.defaultBackend) });
  /** Saves the choices (not the repository or the task) as the defaults for new reviews. */
  let remember = $state(false);
  const noAi = $derived(form.kind === 'none');
  let opening = $state(false);
  let error = $state('');
  /** `--fresh`: the review about to open must not continue the saved one. */
  let fresh = false;

  // `gicio [PATH] [--since REF] [--start] [--fresh]`: the command line wins over the defaults. With
  // remembered defaults (or --start) the review opens right away, unless --fresh ignores them.
  onMount(async () => {
    const args = await api.launchArgs().catch(() => null);
    if (!args) return;
    if (args.fresh) {
      const defaults = defaultSettings();
      fresh = true;
      options = defaults.start;
      form = defaults.defaultBackend;
      recent.repo = '';
    }
    if (args.repo) recent.repo = args.repo;
    if (args.pullRequest) {
      options.scope = 'pr';
      prUrl = args.pullRequest;
    }
    if (args.since) {
      options.scope = 'since';
      options.base = args.since;
    }
    if (args.warning) error = args.warning;
    if ((args.repo || args.pullRequest) && (args.start || (settings.value.skipStartScreen && !args.fresh))) start();
  });

  async function browse() {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir === 'string') recent.repo = dir;
  }

  /** A pull or merge request URL pasted as the repository goes where it belongs. */
  function repoPaste(e: ClipboardEvent) {
    const text = e.clipboardData?.getData('text') ?? '';
    if (!pullRequestLabel(text)) return;
    e.preventDefault();
    prUrl = text.trim();
    options.scope = 'pr';
  }

  async function start() {
    error = '';
    opening = true;
    try {
      if (recent.repo) recent.recent = [recent.repo, ...recent.recent.filter((r) => r !== recent.repo)].slice(0, 8);
      saveRecent($state.snapshot(recent));
      if (remember) await settings.save({ ...settings.value, start: $state.snapshot(options), defaultBackend: $state.snapshot(form) });
      // Starting over keeps the reviewer's description until now; an emptied field means to drop it.
      if (draft?.intent && !intent.trim()) await api.setIntent(null);
      if (isPr) await openPullRequest(prUrl, [recent.repo, ...recent.recent].filter(Boolean), $state.snapshot(options), form, intent, fresh);
      else await openReview(recent.repo, options, form, intent, fresh);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      opening = false;
    }
  }

  const target = $derived(isPr ? !!pullRequestLabel(prUrl) : !!recent.repo && !(options.scope === 'since' && !options.base));
  const canStart = $derived(target && !(options.order === 'ai' && !noAi && !stepCountReady(options.steps)) && !opening);
  const name = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;
</script>

<svelte:window onkeydown={(e) => e.key === 'Enter' && (e.metaKey || e.ctrlKey) && canStart && (e.preventDefault(), start())} />

<div class="start">
  <div class="start-card">
    <div class="row"><h1>gicio</h1><span class="spacer"></span><button class="ghost" onclick={() => (settings.open = true)} title="Settings">⚙ Settings</button></div>

    <div class="form-rows">
      <div class="form-row">
        <span class="form-key">Repository</span>
        <div class="form-val">
          <div class="row">
            <input bind:value={recent.repo} onpaste={repoPaste} placeholder={isPr ? 'optional: a clone of the project to fetch into' : '/path/to/repo'} spellcheck="false" aria-label="Repository" />
            {#if inTauri}<button onclick={browse}>Browse…</button>{/if}
          </div>
          {#if recent.recent.length}
            <div class="recent">{#each recent.recent as r}<button class="link" class:current={r === recent.repo} onclick={() => (recent.repo = r)} title={r}>{name(r)}</button>{/each}</div>
          {/if}
        </div>
      </div>

      <ReviewOptions bind:options bind:form bind:prUrl repo={recent.repo || null} idPrefix="start" />

      <div class="form-row">
        <label class="form-key" for="start-intent">Description</label>
        <div class="form-val intent-field" class:disabled={noAi}>
          <IntentField id="start-intent" bind:value={intent} disabled={noAi} />
          <span class="muted small">{noAi ? 'Off without an AI: only the AI checks the change against the description.' : isPr ? 'Optional: what the change should do. Without it, the AI goes by the title and description of the request (with gh or glab installed), else by the commit messages.' : 'Optional: what the change should do. Without it, the AI goes by the commit messages.'}</span>
        </div>
      </div>

      {#if !noAi}
        <div class="form-row">
          <span class="form-key">First look</span>
          <div class="form-val">
            <label class="toggle"><input type="checkbox" bind:checked={options.aiReview} /> AI review of the whole change right away</label>
            <span class="muted small">Its conclusions wait at the top of To do; its comments sit next to the code, with suggested fixes you apply in one click.</span>
          </div>
        </div>
      {/if}
    </div>

    {#if error}<div class="error">{error}</div>{/if}
    <footer class="start-foot">
      <label class="toggle" title="Use these choices (everything except the repository and the description) for new reviews. To open reviews without this screen, see Settings → Preferences.">
        <input type="checkbox" bind:checked={remember} /> Remember as defaults
      </label>
      <span class="spacer"></span>
      <button class="primary big" disabled={!canStart} onclick={start}>{opening ? (isPr ? 'Fetching…' : 'Opening…') : 'Start review'} <kbd>{isMac ? '⌘↵' : 'Ctrl+↵'}</kbd></button>
    </footer>
  </div>
</div>
