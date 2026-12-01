<script lang="ts">
  import { toAppError, type AppError } from '../app-error';
  import InlineError from './InlineError.svelte';
  import { onDestroy, onMount, untrack } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { api, inTauri } from '../api';
  import { defaultSettings, settings } from '../app-settings.svelte';
  import type { BackendForm } from '../backend-form';
  import { openPullRequest } from '../open-pull-request';
  import { openReview } from '../open-review';
  import { pullRequestLabel } from '../pull-request-url';
  import { loadRecent, saveRecent } from '../settings';
  import { takeStartDraft } from '../start-draft';
  import { baseOf, type StartOptions } from '../start-options';
  import type { ReviewTarget } from '../kept-reviews';
  import { KeptCheck, type StartHow } from '../kept-check.svelte';
  import KeptHint from './KeptHint.svelte';
  import KeptReviewsPicker from './KeptReviewsPicker.svelte';
  import type { LaunchArgs } from '../types';
  import { fitStartWindow } from '../window-size';
  import { stepCountReady } from '../step-count';
  const isMac = typeof navigator !== 'undefined' && /Mac/.test(navigator.platform);
  import { macTitleBar } from '../title-bar';
  import ActivityLogButton from './ActivityLogButton.svelte';
  import { storedSessions } from '../stored-sessions.svelte';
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
  let error = $state<AppError | null>(null);
  /** The window is fitted to the card, which keeps one size whatever is picked. */
  let card: HTMLElement | undefined = $state();
  $effect(() => {
    if (card) fitStartWindow(card);
  });
  /** `--fresh`: the review about to open must not continue the saved one. */
  let fresh = $state(false);
  /** Reviews of the same thing already kept: asked about as soon as the target is chosen. */
  const kept = new KeptCheck({ continueNow: (how) => start(how), failed: (e) => (error = toAppError(e)) });
  /** The command line was read: until then the repository may still change. */
  let ready = $state(false);

  // `gicio [PATH] [--since REF] [--start] [--fresh]`: the command line wins over the defaults. Only
  // --start opens the review right away; otherwise this screen is always shown first.
  onMount(async () => {
    const args = await api.launchArgs().catch(() => null);
    if (args) applyLaunchArgs(args);
    ready = true;
  });
  onDestroy(() => kept.stop());

  function applyLaunchArgs(args: LaunchArgs) {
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
    if (args.warning) error = toAppError(args.warning);
    if ((args.repo || args.pullRequest) && args.start) start();
  }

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

  const targetOf = (): ReviewTarget => (isPr ? { kind: 'request', url: prUrl.trim() } : { kind: 'repository', repo: recent.repo, base: baseOf(options) });
  const sameTarget = (a: ReviewTarget, b: ReviewTarget) => JSON.stringify(a) === JSON.stringify(b);
  /** What was just started over: its review is empty now, and starting it again is no question. */
  const startedOver: ReviewTarget | null = draft ? (draft.pullRequest ? { kind: 'request', url: draft.pullRequest } : { kind: 'repository', repo: draft.repo, base: baseOf(draft.options) }) : null;

  /** Not asked about: `--fresh` starts anew anyway, and what was just started over is empty. */
  const askable = (t: ReviewTarget) => !fresh && !(startedOver && sameTarget(t, startedOver));

  /** Whether the picker was opened by Start review (rather than early). */
  let askedOnStart = $state(false);

  /** `how`: already chosen (continuing a kept review from the early question). */
  async function start(how: StartHow | null = null) {
    if (kept.asking) return;
    error = null;
    opening = true;
    try {
      const t = targetOf();
      if (!how && !askable(t)) how = { fresh, resume: null };
      if (!how) {
        askedOnStart = true;
        how = await kept.howToStart(t).finally(() => (askedOnStart = false));
      }
      if (!how) return;
      if (recent.repo) recent.recent = [recent.repo, ...recent.recent.filter((r) => r !== recent.repo)].slice(0, 8);
      saveRecent($state.snapshot(recent));
      if (remember) await settings.save({ ...settings.value, start: $state.snapshot(options), defaultBackend: $state.snapshot(form) });
      // Starting over keeps the reviewer's description until now; an emptied field means to drop it.
      if (draft?.intent && !intent.trim()) await api.setIntent(null);
      if (isPr) await openPullRequest(prUrl, [recent.repo, ...recent.recent].filter(Boolean), $state.snapshot(options), form, intent, how.fresh, how.resume);
      else await openReview(recent.repo, options, form, intent, how.fresh, null, how.resume);
    } catch (e) {
      error = toAppError(e);
    } finally {
      opening = false;
    }
  }

  const target = $derived(isPr ? !!pullRequestLabel(prUrl) : !!recent.repo && !(options.scope === 'since' && !options.base));
  const canStart = $derived(target && !(options.order === 'ai' && !noAi && !stepCountReady(options.steps)) && !opening);

  // Asked about the kept reviews as soon as what to review is chosen, before the rest is set up.
  const chosenTarget = $derived(ready && !opening && target ? targetOf() : null);
  $effect(() => {
    const t = chosenTarget && askable(chosenTarget) ? chosenTarget : null;
    untrack(() => kept.watch(t));
  });
  const name = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;
</script>

<svelte:window onkeydown={(e) => e.key === 'Enter' && (e.metaKey || e.ctrlKey) && canStart && (e.preventDefault(), start())} />

<div class="start" class:in-window={inTauri}>
  <div class="start-card" class:mac-titlebar={macTitleBar} bind:this={card}>
    <div class="row"><h1>gicio</h1><span class="spacer"></span><ActivityLogButton /><button class="ghost small" onclick={() => storedSessions.show({ repo: recent.repo || null, url: isPr && pullRequestLabel(prUrl) ? prUrl.trim() : null })} title="Kept reviews and clones, their disk usage, and cleaning up">Sessions</button><button class="ghost" onclick={() => (settings.open = true)} title="Settings">⚙ Settings</button></div>

    <div class="start-body">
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

        <div class="form-row" class:off={noAi}>
          <label class="form-key" for="start-intent">Description{#if noAi}<span class="needs-ai">needs an AI</span>{/if}</label>
          <div class="form-val intent-field">
            <IntentField id="start-intent" bind:value={intent} disabled={noAi} fromFile={false} />
          </div>
        </div>

        <div class="form-row" class:off={noAi}>
          <span class="form-key">First look{#if noAi}<span class="needs-ai">needs an AI</span>{/if}</span>
          <div class="form-val">
            <label class="toggle" title="Its conclusions wait at the top of To do; its comments sit next to the code, with suggested fixes you apply in one click."><input type="checkbox" checked={options.aiReview && !noAi} disabled={noAi} onchange={(e) => (options.aiReview = e.currentTarget.checked)} /> AI review of the whole change right away</label>
          </div>
        </div>
      </div>

      {#if error}<div class="error"><InlineError {error} /></div>{/if}
    </div>
    <footer class="start-foot">
      <label class="toggle" title="Use these choices (everything except the repository and the description) for new reviews.">
        <input type="checkbox" bind:checked={remember} /> Remember as defaults
      </label>
      <span class="spacer"></span>
      <KeptHint status={chosenTarget ? kept.status(chosenTarget) : null} choose={() => chosenTarget && kept.reask(chosenTarget)} />
      <button class="primary big" disabled={!canStart} onclick={() => start()}>{opening ? (kept.asking ? 'Choosing…' : isPr ? 'Fetching…' : 'Opening…') : 'Start review'} <kbd>{isMac ? '⌘↵' : 'Ctrl+↵'}</kbd></button>
    </footer>
  </div>
</div>

{#if kept.asking}<KeptReviewsPicker what={isPr ? (pullRequestLabel(prUrl) ?? prUrl) : `${name(recent.repo)} (${options.scope === 'uncommitted' ? 'uncommitted changes' : `since ${options.base}`})`} reviews={kept.asking.reviews} choose={kept.asking.choose} discard={(n) => kept.discardOne(n)} early={!askedOnStart} />{/if}
