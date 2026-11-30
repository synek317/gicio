<script lang="ts">
  import { closeEditor, focusHunk, markKeys } from '../actions';
  import { changedKeys } from '../keys';
  import { hunkProgress } from '../progress';
  import { isOneSided, splitRows, unifiedRows } from '../rows';
  import { app } from '../state.svelte';
  import type { Hunk } from '../types';
  import InlineEditor from './InlineEditor.svelte';
  import LineCell from './LineCell.svelte';
  import { edges, enclosingRange, extendHunk, room } from '../expand';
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
  const shownChanged = $derived((siblings.length ? siblings : [hunk]).reduce((n, h) => n + changedKeys(h).length, 0));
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

  /** The neighbour in this block right across the gap above or below, whose own opened lines are not
   *  shown twice. */
  const neighbour = (above: boolean) => {
    const { topNew, botNew } = edges(hunk);
    if (topNew == null || botNew == null) return null;
    const edge = above ? topNew - 1 - space.before : botNew + 1 + space.after;
    return siblings.find((o) => o.id !== hunk.id && (above ? o.newStart + o.newLen - 1 === edge : o.newStart === edge)) ?? null;
  };
  /** Unchanged lines between this hunk and the next shown code, above and below. */
  const left = $derived.by(() => {
    const up = neighbour(true);
    const down = neighbour(false);
    return {
      before: Math.max(0, space.before - extra.before - (up ? (app.expand[up.id]?.after ?? 0) : 0)),
      after: Math.max(0, space.after - extra.after - (down ? (app.expand[down.id]?.before ?? 0) : 0)),
    };
  });

  /** A gap to a hunk above in this block gets its "all lines" button from that hunk, under it. */
  const hasAbove = $derived(!!neighbour(true));

  function grow(before: number, after: number) {
    app.expand = { ...app.expand, [hunk.id]: { before: extra.before + Math.min(left.before, before), after: extra.after + Math.min(left.after, after) } };
  }

  /** The only hunk of its file shows no header of its own: the file's header has its progress and
   *  buttons, and the rest sits in the row above the code. */
  const head = $derived(!solo || editing || !!hunk.baseId);
  const canFunction = $derived(space.before + space.after > 0);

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
  {#if head}
  <header class="hunk-head">
    <span class="hdr">@@ -{hunk.oldStart},{hunk.oldLen} +{hunk.newStart},{hunk.newLen} @@</span>
    {#if hunk.baseId}<span class="badge" title="The AI split a larger hunk; the rest is in another step">part of hunk</span>{/if}
    <span class="prog">{prog.accepted}/{prog.total} ✓{#if prog.deferred} · {prog.deferred} ⏸{/if}</span>
    <span class="spacer"></span>
    {#if prog.accepted < prog.total && !solo}
      <button onmouseenter={() => previewOn(keys)} onmouseleave={previewOff} onclick={(e) => { e.stopPropagation(); focusHunk(hunk.id); markKeys(keys, 'accepted'); }}>Accept hunk</button>
      <button onclick={(e) => { e.stopPropagation(); markKeys(keys, 'deferred'); }}>Later</button>
    {/if}
    {#if canFunction}<button class="ghost" onclick={wholeFunction} title="Show the whole enclosing function">⤢ Function</button>{/if}
    {#if editing}
      <button class="ghost close-editor" onclick={(e) => { e.stopPropagation(); closeEditor(); }} title="Close the editor (Esc); asks before discarding changes">✕</button>
    {/if}
    {#if solo ? prog.deferred > 0 : prog.accepted + prog.deferred > 0}
      <button class="ghost" onclick={(e) => { e.stopPropagation(); markKeys(keys, null, false); }} title="Back to pending">↺ {prog.accepted === prog.total ? 'Unaccept' : 'Reset'}</button>
    {/if}
  </header>
  {/if}
  {#if editing}
    <InlineEditor hunk={shown} />
  {:else}
  {#if (growsUp && left.before > 0) || (!head && (canFunction || prog.deferred > 0))}
    <div class="expand-row">
      {#if growsUp && left.before > 0}
        <button onclick={(e) => { e.stopPropagation(); grow(STEP, 0); }}>↑ {Math.min(STEP, left.before)} more lines</button>
        {#if left.before > STEP && !hasAbove}<button onclick={(e) => { e.stopPropagation(); grow(left.before, 0); }} title="Show every unchanged line {first ? 'above, up to the start of the file or the previous change' : 'between this change and the one above'}">↕ all {left.before} lines</button>{/if}
      {/if}
      {#if !head}
        <span class="spacer"></span>
        {#if canFunction}<button class="ghost" onclick={wholeFunction} title="Show the whole enclosing function">⤢ Function</button>{/if}
        {#if prog.deferred > 0}<button class="ghost" onclick={(e) => { e.stopPropagation(); markKeys(keys, null, false); }} title="Back to pending">↺ Reset</button>{/if}
      {/if}
    </div>
  {/if}
  {#if split}
    <div class="rows split">
      {#each splitRows(shown) as row, i (i)}
        <div class="srow">
          <LineCell cell={row.left} path={hunk.path} {shownChanged} />
          <LineCell cell={row.right} path={hunk.path} {shownChanged} />
        </div>
      {/each}
    </div>
  {:else}
    <div class="rows unified">
      {#each unifiedRows(shown) as row, i (i)}
        <LineCell cell={row.cell} path={hunk.path} oldNo={row.oldNo} newNo={row.newNo} unified {shownChanged} />
      {/each}
    </div>
  {/if}
  {#if left.after > 0}
    <div class="expand-row">
      <button onclick={(e) => { e.stopPropagation(); grow(0, STEP); }}>↓ {Math.min(STEP, left.after)} more lines</button>
      {#if left.after > STEP}<button onclick={(e) => { e.stopPropagation(); grow(0, left.after); }} title="Show every unchanged line between this change and the next one (or the end of the file)">↕ all {left.after} lines</button>{/if}
    </div>
  {/if}
  {/if}
</section>
