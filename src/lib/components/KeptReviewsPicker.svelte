<script lang="ts">
  import { confirm } from '../confirm';
  import type { KeptChoice, KeptReview } from '../kept-reviews';
  import { formatAge, formatDate } from '../stored-format';

  // Asked when a review is started and reviews of the same thing are already kept: continue one of
  // them, start a new one next to them, or delete them and start anew. `discard` deletes one.
  // `early`: asked as soon as the repository or request was chosen, so a new review is only set up
  // (Start review opens it), while continuing opens the kept one right away.
  let { what, reviews, choose, discard, early = false }: { what: string; reviews: KeptReview[]; choose: (c: KeptChoice | null) => void; discard: (name: string) => Promise<void>; early?: boolean } = $props();
  const newVerb = $derived(early ? 'set up' : 'start');

  /** The row whose Delete was pressed once: a second press deletes it. */
  let arming = $state<string | null>(null);
  let busy = $state(false);
  let error = $state('');
  let first: HTMLButtonElement | undefined = $state();
  $effect(() => first?.focus());

  const percent = (r: KeptReview) => (r.progress && r.progress.total ? Math.round((100 * r.progress.marked) / r.progress.total) : null);
  const plural = (n: number, one: string) => `${n} ${one}${n === 1 ? '' : 's'}`;

  async function remove(name: string) {
    if (arming !== name) return void (arming = name);
    arming = null;
    busy = true;
    error = '';
    try {
      await discard(name);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function replace() {
    const msg = `Delete ${reviews.length === 1 ? 'the kept review' : `all ${reviews.length} kept reviews`} of ${what} and ${newVerb} a new one? Their progress and discussions are deleted for good; code is not touched.`;
    if (await confirm(msg, `Delete and ${newVerb} new`)) choose({ kind: 'replace' });
  }
</script>

<svelte:window onkeydown={(e) => e.key === 'Escape' && (e.stopPropagation(), choose(null))} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg" onclick={() => choose(null)}>
  <div class="modal kept" role="dialog" tabindex="-1" aria-labelledby="kept-title" onclick={(e) => e.stopPropagation()}>
    <h2 id="kept-title">{reviews.length ? `Continue ${reviews.length === 1 ? 'your review' : 'a review'}?` : 'Start the review'}</h2>
    <p class="muted intro">
      {#if reviews.length}{reviews.length === 1 ? 'A review' : `${reviews.length} reviews`} of {what} {reviews.length === 1 ? 'is' : 'are'} already kept.{:else}No reviews of {what} are kept any more.{/if}
    </p>
    {#if reviews.length}
      <ul class="list">
        {#each reviews as r, i (r.name)}
          {@const p = percent(r)}
          <li>
            <div class="main">
              <div class="line">
                <strong>{r.created ? `Started ${formatDate(r.created)}` : 'Start date unknown'}</strong>
                {#if r.setAside}<span class="tag" title="Moved aside when a review was started fresh">moved aside</span>{:else}<span class="tag accent" title="Continued unless you choose otherwise">latest</span>{/if}
              </div>
              <div class="line muted" title={r.path}>
                <span title={r.modified ? new Date(r.modified).toLocaleString() : ''}>last worked on {formatAge(r.modified)}{r.modified ? `, ${formatDate(r.modified)}` : ''}</span>
                {#if p !== null}<span>· {p}% reviewed</span>{/if}
                {#if r.discussions}<span>· {plural(r.discussions, 'discussion')}</span>{/if}
              </div>
            </div>
            <button class="small danger" class:armed={arming === r.name} disabled={busy} onclick={() => remove(r.name)} onblur={() => arming === r.name && (arming = null)} title="Delete this review: its progress and discussions">{arming === r.name ? 'Delete for good?' : 'Delete'}</button>
            {#if i === 0}
              <button class="primary small" bind:this={first} disabled={busy} onclick={() => choose({ kind: 'continue', name: r.name })}>Continue</button>
            {:else}
              <button class="small" disabled={busy} onclick={() => choose({ kind: 'continue', name: r.name })}>Continue</button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if error}<p class="err">{error}</p>{/if}
    <footer class="row">
      <button class="ghost" onclick={() => choose(null)}>Cancel</button>
      <span class="spacer"></span>
      {#if reviews.length}
        <button class="danger" disabled={busy} onclick={replace} title="Delete the reviews above, then {newVerb} a new one">Delete {reviews.length === 1 ? 'it' : 'all'} and {newVerb} new</button>
        <button disabled={busy} onclick={() => choose({ kind: 'new' })} title="{early ? 'Set up a new review (Start review opens it)' : 'Start a new review'}; the ones above stay, moved aside, to come back to">{early ? 'Set up new' : 'Start new'}, keep {reviews.length === 1 ? 'it' : 'them'}</button>
      {:else}
        <button class="primary" bind:this={first} onclick={() => choose({ kind: 'new' })}>{early ? 'Set up a new review' : 'Start new review'}</button>
      {/if}
    </footer>
  </div>
</div>

<style>
  .kept { width: 620px; display: flex; flex-direction: column; gap: 10px; }
  h2 { margin: 0; font-size: 16px; }
  .intro { margin: 0; font-size: 12px; }
  .list { list-style: none; margin: 0; padding: 0; max-height: 50vh; overflow: auto; border: 1px solid var(--border); border-radius: 6px; }
  .list li { display: flex; gap: 8px; align-items: center; padding: 8px 10px; }
  .list li + li { border-top: 1px solid var(--border); }
  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 3px; }
  .line { display: flex; gap: 6px; align-items: baseline; flex-wrap: wrap; font-size: 12px; }
  .line strong { font-size: 13px; }
  .tag { font-size: 11px; padding: 0 6px; border-radius: 8px; border: 1px solid var(--border); white-space: nowrap; }
  .tag.accent { color: var(--accent); border-color: currentColor; }
  button.armed { font-weight: 600; }
  .err { margin: 0; color: var(--err); font-size: 12px; }
  footer { gap: 8px; }
</style>
