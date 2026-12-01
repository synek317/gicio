<script lang="ts">
  import { composeAbout, editLine, markKeys, openComposer, selectionAnchor, selectLine } from '../actions';
  import { anyChoice, lineCount, markChoices } from '../mark-choices';
  import { adoptTextLines } from '../text-selection';
  import type { AnchorInput, MarkStatus } from '../types';
  import { itemsAround } from '../item-keys';
  import { itemLabel } from '../items';
  import { previewOff, previewOn } from '../preview';
  import { texts } from '../texts.svelte';
  import { keyOf } from '../keys';
  import { findReferences, gotoDefinition, lspHandles, lspName, lspUsable } from '../lsp';
  import { app } from '../state.svelte';
  import { reviewWithAi } from '../review-actions';

  const m = $derived(app.menu!);
  /** Measured once shown, so a menu opened near the bottom or the right edge stays in the window. */
  let menuW = $state(230);
  let menuH = $state(0);
  const lsp = $derived(m.side === 'new' && lspUsable(m.path));
  const inDiff = $derived(app.orderedKeys.includes(keyOf(m.path, m.side, m.line)));
  /** Whole items around the clicked line that still have unaccepted changes. */
  const items = $derived.by(() => {
    const t = texts.entries[m.path]?.texts;
    const file = app.files.get(m.path);
    if (!t || t.binary || !file) return [];
    const found = m.side === 'new' ? itemsAround(file, t, [m.line], []) : itemsAround(file, t, [], [m.line]);
    return found.map((it) => ({ ...it, open: it.keys.filter((k) => app.marks.get(k) !== 'accepted') })).filter((it) => it.open.length).slice(0, 5);
  });

  /** Runs an action, then closes the menu. The action reads the clicked position (`m`) first:
   *  closing earlier would clear it. */
  function act(f: () => void) {
    try {
      f();
    } finally {
      app.menu = null;
    }
  }

  /** What the line actions act on: the selected text when the click was on it (its whole lines, as if
   *  selected in the gutter), else the selected lines when the click is among them, else this line. */
  const target = $derived.by((): { label: string; keys: string[]; anchor: AnchorInput } => {
    const here = keyOf(m.path, m.side, m.line);
    const line: AnchorInput = { path: m.path, side: m.side, start: m.line, end: m.line };
    if (m.text) return { label: m.text.rows.size > 1 ? 'the selected lines' : 'this line', keys: m.text.keys, anchor: m.text.anchor };
    if (app.selSet.has(here) && app.selection.length > 1) return { label: 'the selected lines', keys: app.selection, anchor: selectionAnchor() ?? line };
    return { label: 'this line', keys: inDiff ? [here] : [], anchor: line };
  });
  const choices = $derived(markChoices(target.keys));
  const many = $derived(target.keys.length > 1);

  /** Selected text first becomes the gutter selection of its lines, as the keys do with it. */
  function mark(keys: string[], status: MarkStatus | null) {
    // Like the box next to selected lines: they are done with, the next pending hunk gets the focus.
    const asSelection = !!m.text || target.keys === app.selection;
    if (m.text) adoptTextLines(m.text);
    markKeys(keys, status, asSelection);
  }

  const canTalk = $derived(app.view?.kind === 'chunk' || app.view?.kind === 'file' || app.view?.kind === 'todo');
  // The accept items highlight their lines while pointed at; closing the menu ends that.
  $effect(() => previewOff);

  function reviewHere() {
    reviewWithAi({ kind: 'lines', ...target.anchor });
  }

  function ask() {
    if (m.text) {
      if (!adoptTextLines(m.text)) return composeAbout(m.text.anchor);
    } else if (inDiff && !app.selSet.has(keyOf(m.path, m.side, m.line))) selectLine(keyOf(m.path, m.side, m.line), 'set');
    openComposer(inDiff || !!m.text);
  }
</script>

{#snippet marks()}
  {#if choices.accept.length}<button onmouseenter={() => previewOn(choices.accept)} onmouseleave={previewOff} onclick={() => act(() => mark(choices.accept, 'accepted'))}>✓ Accept {target.label} {#if many}<span class="muted">{lineCount(choices.accept.length)}</span>{/if}</button>{/if}
  {#if choices.defer.length}<button onclick={() => act(() => mark(choices.defer, 'deferred'))}>⏸ Later <span class="muted">put {many ? lineCount(choices.defer.length) : 'it'} in To do</span></button>{/if}
  {#if choices.undefer.length}<button onclick={() => act(() => mark(choices.undefer, null))}>Back to pending <span class="muted">{many ? `${lineCount(choices.undefer.length)} from To do` : 'from To do'}</span></button>{/if}
  {#if choices.unaccept.length}<button onclick={() => act(() => mark(choices.unaccept, null))}>↺ Unaccept {target.label} {#if many}<span class="muted">{lineCount(choices.unaccept.length)}</span>{/if}</button>{/if}
{/snippet}

{#snippet talk()}
  {#if canTalk}
    <button onclick={() => act(ask)}>New discussion about {target.label}… <kbd>c</kbd></button>
    {#if app.aiOn}<button onclick={() => act(reviewHere)}>AI review {target.label}</button>{/if}
  {/if}
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="menu-bg" onclick={() => (app.menu = null)} oncontextmenu={(e) => { e.preventDefault(); app.menu = null; }}>
  <div class="menu" bind:offsetWidth={menuW} bind:offsetHeight={menuH} style="left:{Math.max(4, Math.min(m.x, window.innerWidth - menuW - 4))}px; top:{Math.max(4, Math.min(m.y, window.innerHeight - menuH - 4))}px" onclick={(e) => e.stopPropagation()}>
    {#if m.text}
      <!-- Selected text: what to do with its lines comes first. -->
      <div class="muted small menu-note">Selected text · {m.text.anchor.start === m.text.anchor.end ? `line ${m.text.anchor.start}` : `lines ${m.text.anchor.start}–${m.text.anchor.end}`}</div>
      {@render talk()}
      {@render marks()}
      <hr />
    {/if}
    <button disabled={!lsp} onclick={() => act(() => gotoDefinition(m.path, m.line, m.character))}>Go to definition <kbd>⌘-click</kbd></button>
    <button disabled={!lsp} onclick={() => act(() => findReferences(m.path, m.line, m.character))}>Find references</button>
    <button disabled={!lsp} onclick={() => act(() => (app.rename = { path: m.path, line: m.line, character: m.character }))}>Rename symbol… <kbd>F2</kbd></button>
    {#if !m.text && anyChoice(choices)}
      <hr />
      {@render marks()}
    {/if}
    {#if items.length}
      <hr />
      {#each items as it}
        <button onmouseenter={() => previewOn(it.open)} onmouseleave={previewOff} onclick={() => act(() => markKeys(it.open, 'accepted', false))}>✓ Accept {it.side === 'old' ? 'removed ' : ''}{itemLabel(it.item)} <span class="muted">{it.open.length} lines</span></button>
      {/each}
    {/if}
    <hr />
    <button disabled={m.side !== 'new'} onclick={() => act(() => editLine(m.path, m.line))}>Edit here <kbd>e</kbd></button>
    {#if !m.text}{@render talk()}{/if}
    {#if !lsp && m.side === 'new' && lspHandles(m.path)}
      {#if app.lsp.state === 'missing' || app.lsp.state === 'failed'}
        <button onclick={() => act(() => (app.lspPrompt = 'open'))}>{lspName()} {app.lsp.state === 'missing' ? 'is not installed' : 'failed'}…</button>
      {:else}
        <div class="muted small menu-note">{lspName()}: {app.lsp.state}</div>
      {/if}
    {/if}
  </div>
</div>
