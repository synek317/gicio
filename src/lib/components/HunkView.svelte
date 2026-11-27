<script lang="ts">
  import { closeEditor, focusHunk, markKeys } from '../actions';
  import { changedKeys } from '../keys';
  import { hunkProgress } from '../progress';
  import { isOneSided, splitRows, unifiedRows } from '../rows';
  import { app } from '../state.svelte';
  import type { Hunk } from '../types';
  import InlineEditor from './InlineEditor.svelte';
  import LineCell from './LineCell.svelte';
  import { enclosingRange, extendHunk, room } from '../expand';
  import { texts } from '../texts.svelte';
  import { previewOff, previewOn } from '../preview';

  /** `solo`: the only hunk of its file block, whose header already accepts, defers and unaccepts these
   *  lines, so the hunk does not repeat those buttons. `siblings`: the hunks shown in the same block,
   *  which bound how far it can grow; `first`: it is the top one. */
  let { hunk, solo = false, siblings = [], first = true }: { hunk: Hunk; solo?: boolean; siblings?: Hunk[]; first?: boolean } = $props();

  const focused = $derived(app.focusedHunk === hunk.id);
  const editing = $derived(app.editing?.hunk === hunk.id);
  const prog = $derived(hunkProgress(hunk, app.marks));
  const keys = $derived(changedKeys(hunk));
  const status = $derived(app.files.get(hunk.path)?.status);
  // A file with only one side gets the full width even in the side-by-side layout.
  const split = $derived(app.layout === 'split' && !isOneSided(app.files.get(hunk.path)?.hunks ?? [hunk]));

  const STEP = 20;
  const newText = $derived(texts.entries[hunk.path]?.texts?.new ?? null);
  const newLines = $derived(newText?.split('\n') ?? []);
  const lineCount = $derived(newText == null ? 0 : newText.endsWith('\n') ? newLines.length - 1 : newLines.length);
  const extra = $derived(app.expand[hunk.id] ?? { before: 0, after: 0 });
  const space = $derived(newText == null || status === 'deleted' ? { before: 0, after: 0 } : room(hunk, [...(app.files.get(hunk.path)?.hunks ?? []), ...siblings.filter((s) => s.id !== hunk.id)], lineCount));
  /** A short gap to the hunk above is opened in one go from there, so it gets no second button here. */
  const growsUp = $derived(first || space.before > STEP);
  const shown = $derived(extendHunk(hunk, extra, newLines));

  function grow(before: number, after: number) {
    app.expand = { ...app.expand, [hunk.id]: { before: Math.min(space.before, extra.before + before), after: Math.min(space.after, extra.after + after) } };
  }

  async function wholeFunction(e: MouseEvent) {
    e.stopPropagation();
    const news = hunk.lines.map((l) => l.newNo).filter((n): n is number => n != null);
    if (!news.length) return;
    const r = await enclosingRange(hunk.path, news[0], news[news.length - 1], newLines);
    if (!r) return app.toast('No enclosing function found');
    const before = Math.max(0, news[0] - r[0] - extra.before);
    const after = Math.max(0, r[1] - news[news.length - 1] - extra.after);
    if (!before && !after) return app.toast('The whole function is already shown');
    grow(before, after);
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<section
  class="hunk"
  class:focused
  class:editing
  class:done={prog.pending === 0}
  id="hunk-{hunk.id}"
  onclick={() => (app.focusedHunk = hunk.id)}
  onmouseenter={() => (app.hoverPath = hunk.path)}
  onmouseleave={() => app.hoverPath === hunk.path && (app.hoverPath = null)}
>
  <header class="hunk-head">
    <span class="hdr">@@ -{hunk.oldStart},{hunk.oldLen} +{hunk.newStart},{hunk.newLen} @@</span>
    {#if hunk.baseId}<span class="badge" title="The AI split a larger hunk; the rest is in another step">part of hunk</span>{/if}
    <span class="prog">{prog.accepted}/{prog.total} ✓{#if prog.deferred} · {prog.deferred} ⏸{/if}</span>
    <span class="spacer"></span>
    {#if prog.accepted < prog.total && !solo}
      <button onmouseenter={() => previewOn(keys)} onmouseleave={previewOff} onclick={(e) => { e.stopPropagation(); focusHunk(hunk.id); markKeys(keys, 'accepted'); }}>Accept hunk</button>
      <button onclick={(e) => { e.stopPropagation(); markKeys(keys, 'deferred'); }}>Later</button>
    {/if}
    {#if space.before + space.after > 0}<button class="ghost" onclick={wholeFunction} title="Show the whole enclosing function">⤢ Function</button>{/if}
    {#if editing}
      <button class="ghost close-editor" onclick={(e) => { e.stopPropagation(); closeEditor(); }} title="Close the editor (Esc); asks before discarding changes">✕</button>
    {/if}
    {#if solo ? prog.deferred > 0 : prog.accepted + prog.deferred > 0}
      <button class="ghost" onclick={(e) => { e.stopPropagation(); markKeys(keys, null, false); }} title="Back to pending">↺ {prog.accepted === prog.total ? 'Unaccept' : 'Reset'}</button>
    {/if}
  </header>
  {#if editing}
    <InlineEditor hunk={shown} />
  {:else}
  {#if growsUp && extra.before < space.before}
    <div class="expand-row"><button onclick={(e) => { e.stopPropagation(); grow(STEP, 0); }}>↑ {Math.min(STEP, space.before - extra.before)} more lines</button></div>
  {/if}
  {#if split}
    <div class="rows split">
      {#each splitRows(shown) as row, i (i)}
        <div class="srow">
          <LineCell cell={row.left} path={hunk.path} />
          <LineCell cell={row.right} path={hunk.path} />
        </div>
      {/each}
    </div>
  {:else}
    <div class="rows unified">
      {#each unifiedRows(shown) as row, i (i)}
        <LineCell cell={row.cell} path={hunk.path} oldNo={row.oldNo} newNo={row.newNo} unified />
      {/each}
    </div>
  {/if}
  {#if extra.after < space.after}
    <div class="expand-row"><button onclick={(e) => { e.stopPropagation(); grow(0, STEP); }}>↓ {Math.min(STEP, space.after - extra.after)} more lines</button></div>
  {/if}
  {/if}
</section>
