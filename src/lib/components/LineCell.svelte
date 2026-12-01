<script lang="ts">
  import { definitionAtPointer, hoverCode, leaveCode } from '../lsp';
  import { texts } from '../texts.svelte';
  import { app } from '../state.svelte';
  import { revealDiscussion } from '../actions';
  import { renderMarkdown } from '../markdown';
  import { settings } from '../app-settings.svelte';
  import { openMenu } from '../menu';
  import type { Cell } from '../rows';
  import CodeText from './CodeText.svelte';
  import Gutter from './Gutter.svelte';
  import DiscussionBadge from './DiscussionBadge.svelte';
  import FindingCard from './FindingCard.svelte';
  import { itemStarts } from '../item-keys';
  import { itemLabel } from '../items';
  import { markKeys } from '../actions';
  import { previewOff, previewOn } from '../preview';
  import { fitInLine } from '../fit-in-line';

  /** `shownChanged`: changed lines of this file shown in its block, all accepted by the file's header. */
  let { cell, path, oldNo = null, newNo = null, unified = false, shownChanged = 0 }: { cell: Cell | null; path: string; oldNo?: number | null; newNo?: number | null; unified?: boolean; shownChanged?: number } = $props();

  const status = $derived(cell?.key ? app.marks.get(cell.key) : undefined);
  const selected = $derived(!!cell?.key && app.selSet.has(cell.key));
  const discussions = $derived(cell ? (app.discussionLines.get(`${path}|${cell.side}|${cell.no}`) ?? []) : []);
  const notes = $derived(cell ? (app.noteLines.get(`${path}|${cell.side}|${cell.no}`) ?? []) : []);
  let showNotes = $state(settings.value.prefs.notesExpanded);
  /** Items (fn, struct, use group…) starting on this line, with their unaccepted changed lines. */
  const startsHere = $derived.by(() => {
    if (!cell) return [];
    const t = texts.entries[path]?.texts;
    const file = app.files.get(path);
    if (!t || t.binary || !file) return [];
    return (itemStarts(file, t).get(`${cell.side}|${cell.no}`) ?? [])
      .map((it) => ({ ...it, open: it.keys.filter((k) => app.marks.get(k) !== 'accepted') }))
      .filter((it) => it.open.length);
  });
  const findings = $derived(cell ? (app.findingLines.get(`${path}|${cell.side}|${cell.no}`) ?? []) : []);
  // A finding box is shown once, on its first line.
  const findingsHere = $derived(findings.filter((f) => f.line === cell?.no));

  /** A chip on a block of changed lines (its first new line, else its first line) accepts the whole
   *  block or takes it back. It shows while any line of the block is hovered. A block that is all the
   *  changes shown of its file (e.g. an added or deleted file) gets none: the file's header accepts the same. */
  const blockOpen = $derived(cell?.block?.filter((k) => app.marks.get(k) !== 'accepted') ?? []);
  const blockChip = $derived(!!cell?.key && !!cell.block && cell.block.length > 1 && cell.key === (cell.block.find((k) => k.startsWith('new:')) ?? cell.block[0]) && cell.block.length < shownChanged);
  function blockHover(on: boolean) {
    if (!cell?.block) return;
    if (on) app.hoverBlock = cell.block[0];
    else if (app.hoverBlock === cell.block[0]) app.hoverBlock = null;
  }
  function chipHover(on: boolean) {
    if (on) previewOn(blockOpen);
    else previewOff();
  }
  function acceptBlock(e: MouseEvent) {
    e.stopPropagation();
    if (!cell?.block) return;
    markKeys(blockOpen.length ? blockOpen : cell.block, blockOpen.length ? 'accepted' : null, false);
    previewOff();
  }

  function click(e: MouseEvent) {
    if (cell && (e.metaKey || e.ctrlKey) && cell.side === 'new') {
      e.preventDefault();
      definitionAtPointer(e, path, cell.no);
    }
  }
</script>

{#if cell}
  <!-- svelte-ignore a11y_no_static_element_interactions (hovering a line only shows its block's chip) -->
  <div
    class="line {cell.kind} {status ?? ''}"
    class:has-finding={findings.length > 0}
    class:preview={!!cell.key && app.preview.has(cell.key)}
    class:selected
    data-line="{path}|{cell.side}|{cell.no}"
    onmouseenter={() => blockHover(true)}
    onmouseleave={() => blockHover(false)}
  >
    <Gutter {cell} {oldNo} {newNo} {status} {unified} />
    <span class="tmark">
      {#if findingsHere.length}
        <button class="finding-dot sev-{findingsHere[0].severity}" class:on={showNotes} title={findingsHere.map((f) => f.title).join('\n')} onclick={() => (showNotes = !showNotes)}>!</button>
      {:else if notes.length}
        <button class="note-dot" class:on={showNotes} title={notes.map((n) => n.text).join('\n\n')} onclick={() => (showNotes = !showNotes)}>?</button>
      {:else if discussions.length}
        {@const first = discussions.find((t) => t.anchor?.start === cell.no) ?? null}
        {#if first}
          <button class="discussion-mark" class:sel={app.activeDiscussion === first.id} title="Discussion #{app.discussionNo.get(first.id)}{discussions.length > 1 ? ` and ${discussions.length - 1} more here` : ''}" onclick={() => revealDiscussion(first)}><DiscussionBadge discussion={first} size="xs" selected={app.activeDiscussion === first.id} /></button>
        {:else}
          <button class="discussion-span" class:sel={discussions.some((t) => t.id === app.activeDiscussion)} title="Discussion #{app.discussionNo.get(discussions[0].id)}" aria-label="Discussion #{app.discussionNo.get(discussions[0].id)}" onclick={() => revealDiscussion(discussions[0])}></button>
        {/if}
      {/if}
    </span>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
    <code
      class="code"
      onmousemove={(e) => cell.side === 'new' && hoverCode(e, path, cell.no)}
      onmouseleave={leaveCode}
      onclick={click}
      oncontextmenu={(e) => openMenu(e, path, cell.side, cell.no)}
    ><CodeText tokens={texts.tokens(path, cell.side, cell.no)} text={cell.text} hl={cell.hl} />{#if startsHere.length || blockChip}<span class="chip-anchor"><span class="chips" use:fitInLine>{#each startsHere as it}<button
          class="item-chip inline"
          onclick={(e) => { e.stopPropagation(); markKeys(it.open, 'accepted', false); }}
          onmouseenter={() => previewOn(it.open)}
          onmouseleave={previewOff}
          title="Accept all {it.open.length} unaccepted changed line(s) of {itemLabel(it.item)}, lines {it.item.start}–{it.item.end}"
        >✓ {itemLabel(it.item)}</button>{/each}{#if blockChip && cell.block}<button
          class="item-chip inline block-chip"
          class:hot={app.hoverBlock === cell.block[0]}
          class:undo={!blockOpen.length}
          onclick={acceptBlock}
          onmouseenter={() => chipHover(true)}
          onmouseleave={() => chipHover(false)}
          title={blockOpen.length ? `Accept this block of changed lines (${blockOpen.length} of ${cell.block.length} lines still unaccepted)` : 'This block is accepted. Click to make it pending again'}
        >{blockOpen.length ? `✓ block · ${blockOpen.length} lines` : '↺ block'}</button>{/if}</span></span>{/if}</code>
    {#if showNotes && (notes.length || findingsHere.length)}
      <div class="note-box md">
        {#each findingsHere as f (f.id)}<FindingCard finding={f} compact />{/each}
        {#each notes as n}<div>{@html renderMarkdown(n.text)}</div>{/each}
      </div>
    {/if}
  </div>
{:else}
  <div class="line filler"><span class="gutter"></span><span class="tmark"></span><code class="code"></code></div>
{/if}
