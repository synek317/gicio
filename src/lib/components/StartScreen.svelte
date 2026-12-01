<script lang="ts">
  import { toAppError, type AppError } from '../app-error';
  import InlineError from './InlineError.svelte';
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
  import { baseOf, type StartOptions } from '../start-options';
  import { discardKeptReviews, keptReviews, type KeptChoice, type KeptReview, type ReviewTarget } from '../kept-reviews';
  import KeptReviewsPicker from './KeptReviewsPicker.svelte';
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
  let fresh = false;
  /** Reviews of the same thing already kept, while the reviewer picks what to do with them. */
  let kept = $state<{ target: ReviewTarget; reviews: KeptReview[]; choose: (c: KeptChoice | null) => void } | null>(null);

  // `gicio [PATH] [--since REF] [--start] [--fresh]`: the command line wins over the defaults. Only
  // --start opens the review right away; otherwise this screen is always shown first.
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
    if (args.warning) error = toAppError(args.warning);
    if ((args.repo || args.pullRequest) && args.start) start();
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

  const targetOf = (): ReviewTarget => (isPr ? { kind: 'request', url: prUrl.trim() } : { kind: 'repository', repo: recent.repo, base: baseOf(options) });
  const sameTarget = (a: ReviewTarget, b: ReviewTarget) => JSON.stringify(a) === JSON.stringify(b);
  /** What was just started over: its review is empty now, and starting it again is no question. */
  const startedOver: ReviewTarget | null = draft ? (draft.pullRequest ? { kind: 'request', url: draft.pullRequest } : { kind: 'repository', repo: draft.repo, base: baseOf(draft.options) }) : null;

  /** How to start when reviews of the same thing are kept: continue one (`resume`), start anew
   *  next to them (`fresh`), or delete them first. `null`: the reviewer changed their mind. */
  async function askAboutKept(): Promise<{ fresh: boolean; resume: string | null } | null> {
    const target = targetOf();
    if (fresh || (startedOver && sameTarget(target, startedOver))) return { fresh, resume: null };
    // Cannot tell (no such repository, a bad URL): opening says why.
    const reviews = await keptReviews(target).catch(() => []);
    if (!reviews.length) return { fresh: false, resume: null };
    const choice = await new Promise<KeptChoice | null>((choose) => (kept = { target, reviews, choose }));
    kept = null;
    if (!choice) return null;
    if (choice.kind === 'continue') return { fresh: false, resume: choice.name };
    if (choice.kind === 'replace') await discardKeptReviews(target, reviews.map((r) => r.name));
    return { fresh: true, resume: null };
  }

  async function discardOne(name: string) {
    if (!kept) return;
    await discardKeptReviews(kept.target, [name]);
    kept.reviews = kept.reviews.filter((r) => r.name !== name);
  }

  async function start() {
    error = null;
    opening = true;
    try {
      const how = await askAboutKept();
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
  const name = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;
</script>

<svelte:window onkeydown={(e) => e.key === 'Enter' && (e.metaKey || e.ctrlKey) && canStart && (e.preventDefault(), start())} />

<div class="start" class:in-window={inTauri}>
  <div class="start-card" class:mac-titlebar={macTitleBar} bind:this={card}>
    <div class="row"><h1>gicio</h1><span class="spacer"></span><ActivityLogButton /><button class="ghost small" onclick={() => storedSessions.show()} title="Kept reviews and clones, their disk usage, and cleaning up">Sessions</button><button class="ghost" onclick={() => (settings.open = true)} title="Settings">⚙ Settings</button></div>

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
      <button class="primary big" disabled={!canStart} onclick={start}>{opening ? (kept ? 'Choosing…' : isPr ? 'Fetching…' : 'Opening…') : 'Start review'} <kbd>{isMac ? '⌘↵' : 'Ctrl+↵'}</kbd></button>
    </footer>
  </div>
</div>

{#if kept}<KeptReviewsPicker what={isPr ? (pullRequestLabel(prUrl) ?? prUrl) : `${name(recent.repo)} (${options.scope === 'uncommitted' ? 'uncommitted changes' : `since ${options.base}`})`} reviews={kept.reviews} choose={kept.choose} discard={discardOne} />{/if}
