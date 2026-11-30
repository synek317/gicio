<script lang="ts">
  import { api } from '../api';
  import { host, newDraft, planOf, problem, steps, type HandBackDraft } from '../hand-back';
  import { app } from '../state.svelte';
  import type { HandBackInfo } from '../types';
  import HandBackConfirm from './HandBackConfirm.svelte';
  import HandBackDone from './HandBackDone.svelte';
  import HandBackFields from './HandBackFields.svelte';
  import HandBackOptions from './HandBackOptions.svelte';

  /** Wrapping up the review of a pull or merge request: approve it, suggest the reviewer's changes
   *  on its lines, or open a new request with them. Nothing reaches the forge before a second,
   *  explicit confirmation listing every step. */
  let info = $state<HandBackInfo | null>(null);
  let draft = $state<HandBackDraft | null>(null);
  let phase = $state<'form' | 'confirm' | 'done'>('form');
  let busy = $state(false);
  let result = $state<{ done: string[]; link: string | null } | null>(null);

  async function load() {
    try {
      info = await api.pullRequestHandBackInfo();
      draft ??= newDraft(info);
    } catch (e) {
      app.fail(e);
      app.showFinish = false;
    }
  }
  load();

  const why = $derived(info && draft ? problem(draft, info) : null);
  const plan = $derived(draft ? planOf(draft) : null);
  const forge = $derived(info ? host(info) : app.snap?.pullRequest?.url.includes('/-/merge_requests/') ? 'GitLab' : 'GitHub');

  function close() {
    if (!busy) app.showFinish = false;
  }

  async function send() {
    if (!plan || phase !== 'confirm') return;
    busy = true;
    try {
      const r = await api.handBackPullRequest(plan);
      app.applySnapshot(r.snapshot);
      busy = false;
      if (r.link) {
        result = { done: r.done, link: r.link };
        phase = 'done';
      } else {
        app.toast(r.done.join('\n'));
        app.showFinish = false;
      }
    } catch (e) {
      app.fail(e);
      busy = false;
      phase = 'form';
      // Some steps may have happened: show the request and the review copy as they are now.
      info = null;
      await load();
    }
  }

  function escape() {
    if (phase === 'confirm' && !busy) phase = 'form';
    else close();
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && escape()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal finish-dialog" onclick={(e) => e.stopPropagation()}>
    <h2>Submit review{info ? ` of ${info.label}` : ''}</h2>
    {#if phase === 'done' && result}
      <HandBackDone done={result.done} link={result.link} />
    {:else if !info || !draft}
      <p class="muted">Asking {forge} about the request…</p>
    {:else if phase === 'form'}
      <HandBackOptions bind:draft {info} {busy} />
      <HandBackFields bind:draft {info} {busy} />
      {#if why}<p class="muted small">{why}</p>{/if}
    {:else if plan}
      <HandBackConfirm steps={steps(plan, info)} host={forge} />
    {/if}
    <footer class="row">
      {#if phase === 'done'}
        <span class="spacer"></span>
        <button class="primary" onclick={close}>Close</button>
      {:else if phase === 'form'}
        <button class="ghost" disabled={busy} onclick={close}>Cancel</button>
        <span class="spacer"></span>
        <button class="primary" disabled={busy || !info || !!why} onclick={() => (phase = 'confirm')}>Review and send…</button>
      {:else}
        <button class="ghost" disabled={busy} onclick={() => (phase = 'form')}>Back</button>
        <span class="spacer"></span>
        <button class="primary" disabled={busy} onclick={send}>{busy ? 'Sending…' : `Yes, send to ${forge}`}</button>
      {/if}
    </footer>
  </div>
</div>
