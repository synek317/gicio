<script lang="ts">
  import { go } from '../actions';
  import { api, inTauri } from '../api';
  import { app } from '../state.svelte';
  import type { FinishAction } from '../types';

  /** What to do with the accepted changes, and whether to close gicio: by itself when everything is
   *  reviewed, or any time from the top bar (then only what is accepted so far counts). */
  const ALL: { id: FinishAction; label: string; hint: string }[] = [
    { id: 'stage', label: 'Stage', hint: 'stage the accepted changes' },
    { id: 'commit', label: 'Commit', hint: 'stage the accepted changes and commit them' },
    { id: 'amend', label: 'Amend last commit', hint: 'stage the accepted changes and add them to the last commit' },
  ];

  /** With staging in git the accepted lines are staged already. */
  const ACTIONS = ALL.filter((a) => a.id !== 'stage' || app.snap?.stageMode !== 'index');
  let action = $state<FinishAction>('commit');
  const p = $derived(app.overall);
  const acceptedFiles = $derived(new Set(app.snap?.marks.filter((m) => m.status === 'accepted').map((m) => m.path)).size);
  let message = $state('');
  let amendLoaded = false;
  let busy = $state<'' | 'suggest' | 'apply'>('');
  const needsMessage = $derived(action === 'commit' || action === 'amend');

  $effect(() => {
    if (action !== 'amend' || amendLoaded) return;
    amendLoaded = true;
    if (!message.trim()) api.lastCommitMessage().then((m) => (message ||= m), (e) => app.toast(String(e), 'error'));
  });

  function close() {
    if (!busy) app.showFinish = false;
  }

  async function suggest() {
    busy = 'suggest';
    try {
      await api.stageAccepted();
      message = await api.suggestCommitMessage();
    } catch (e) {
      app.toast(String(e), 'error');
    }
    busy = '';
  }

  async function finish(quit: boolean) {
    busy = 'apply';
    try {
      const [done, snap] = await api.finishReview(action, needsMessage ? message : null);
      app.applySnapshot(snap);
      app.toast(done);
      busy = '';
      app.showFinish = false;
      if (!quit) return;
      if (inTauri) await api.quitApp();
      else {
        app.snap = null;
        app.view = null;
      }
    } catch (e) {
      app.toast(String(e), 'error');
      busy = '';
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && close()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={close}>
  <div class="modal finish-dialog" onclick={(e) => e.stopPropagation()}>
    <h2>{app.finished ? 'Review finished' : 'Finish review'}</h2>
    {#if app.finished}
      <p class="muted">Every change is accepted. What should happen to it?</p>
    {:else}
      <p class="muted">{p.accepted} of {p.total} lines accepted, in {acceptedFiles} file(s). Only those are staged or committed; the rest stays as it is, and you can keep reviewing.</p>
      {#if app.todo.length}
        <p class="warn-text small">{app.todo.length} item(s) still in To do. <button class="link small" onclick={() => { app.showFinish = false; go({ kind: 'todo' }); }}>Show them</button></p>
      {/if}
    {/if}
    <fieldset>
      {#each ACTIONS as a (a.id)}
        <label class="choice">
          <input type="radio" name="finish-action" value={a.id} bind:group={action} disabled={!!busy} />
          <span>{a.label} <span class="muted small">{a.hint}</span></span>
        </label>
      {/each}
    </fieldset>
    {#if needsMessage}
      <textarea rows="7" bind:value={message} placeholder="Commit message" disabled={!!busy}></textarea>
      {#if app.aiOn}
        <div class="row">
          <button disabled={!!busy} onclick={suggest}>{busy === 'suggest' ? 'Writing…' : 'Suggest message with AI'}</button>
        </div>
      {/if}
    {/if}
    <footer class="row">
      <button class="ghost" disabled={!!busy} onclick={close}>Cancel</button>
      <span class="spacer"></span>
      <button disabled={!!busy || (needsMessage && !message.trim())} onclick={() => finish(false)}>Apply and keep reviewing</button>
      <button class="primary" disabled={!!busy || (needsMessage && !message.trim())} onclick={() => finish(true)}>
        {busy === 'apply' ? 'Working…' : 'Apply and close gicio'}
      </button>
    </footer>
  </div>
</div>
