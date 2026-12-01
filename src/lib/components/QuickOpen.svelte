<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { parseFileQuery } from '../file-match';
  import { actionFor } from '../hotkeys';
  import { comboOf, prettyCombo } from '../keymap';
  import { matchMarks } from '../match-marks';
  import { openPaletteWith } from '../palette.svelte';
  import { quickOpen } from '../quick-open.svelte';
  import { fileEntries, rankFiles, recentPaths, viewPath, type FileResult } from '../quick-open-files';
  import { showFile } from '../show-file';
  import { app } from '../state.svelte';

  /** Go to file (⌘P): any file of the repository by a few letters of its name or path, the files of
   *  the change first. "name:42" goes to line 42; ">" switches to the command palette. */
  let query = $state('');
  let index = $state(0);
  let input: HTMLInputElement | undefined = $state();
  let list: HTMLElement | undefined = $state();

  const parsed = $derived(parseFileQuery(query));
  const entries = $derived(fileEntries(app.snap?.files ?? [], quickOpen.repoFiles ?? []));
  const current = viewPath(app.view);
  const recent = recentPaths(app.view, app.history);
  const shown = $derived(rankFiles(parsed, entries, recent));
  const reading = $derived(quickOpen.repoFiles === null && !!parsed.text);

  // Nothing typed: the file shown before this one is selected, so ⌘P ↵ goes back and forth.
  $effect(() => {
    void parsed.text;
    index = untrack(() => (!parsed.text && current && shown[0]?.entry.path === current && shown.length > 1 ? 1 : 0));
  });
  $effect(() => {
    if (query.startsWith('>')) {
      close();
      openPaletteWith(query.slice(1).trimStart());
    }
  });
  $effect(() => {
    input?.focus();
  });

  function close() {
    quickOpen.open = false;
  }

  function choose(r: FileResult | undefined, inEditor: boolean) {
    if (!r) return;
    close();
    // Let the dialog go away first, so the file it opens gets the focus.
    tick().then(() => showFile(r.entry.path, parsed.line, inEditor));
  }

  function move(delta: number) {
    if (!shown.length) return;
    index = (index + delta + shown.length) % shown.length;
    tick().then(() => list?.querySelector('.active')?.scrollIntoView({ block: 'nearest' }));
  }

  function onKey(e: KeyboardEvent) {
    const combo = comboOf(e);
    if (e.key === 'ArrowDown') move(1);
    else if (e.key === 'ArrowUp') move(-1);
    else if (e.key === 'PageDown') move(Math.min(10, shown.length - 1 - index) || 1);
    else if (e.key === 'PageUp') move(-Math.min(10, index) || -1);
    else if (e.key === 'Enter') choose(shown[index], combo === 'mod+enter');
    else if (e.key === 'Escape') close();
    // Its own shortcut again moves down the list (hold ⌘, press P a few times, then ↵).
    else if (combo && actionFor(combo) === 'quickOpen') move(1);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  const dirOf = (path: string) => path.slice(0, path.lastIndexOf('/') + 1);
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="modal-bg palette-bg" onclick={close}>
  <div class="palette" onclick={(e) => e.stopPropagation()}>
    <input bind:this={input} bind:value={query} onkeydown={onKey} placeholder="Go to file… (name:line goes to a line, > runs a command)" spellcheck="false" />
    <ul bind:this={list}>
      {#each shown as r, i (r.entry.path)}
        {@const dir = dirOf(r.entry.path)}
        <li>
          <button class:active={i === index} onmousemove={() => (index = i)} onclick={(e) => choose(r, e.metaKey || e.ctrlKey)} title={r.entry.path}>
            <span class="qo-name">{#each matchMarks(r.entry.path, r.at, dir.length) as m}{#if m.hit}<b>{m.text}</b>{:else}{m.text}{/if}{/each}</span>
            <!-- Cut from the left: the folders nearest the file say the most. -->
            <span class="qo-dir muted"><span dir="ltr">{#each matchMarks(dir.slice(0, -1), r.at) as m}{#if m.hit}<b>{m.text}</b>{:else}{m.text}{/if}{/each}</span></span>
            {#if r.entry.path === current}<span class="muted small">shown</span>{/if}
            {#if r.entry.status}<span class="status s-{r.entry.status}" title="{r.entry.status} in this change">{r.entry.status[0]}</span>{/if}
          </button>
        </li>
      {:else}
        {#if !reading}<li class="muted palette-none">No file matches.</li>{/if}
      {/each}
      {#if reading}<li class="muted palette-none">Reading the repository's files…</li>{/if}
    </ul>
    <p class="qo-hint muted small">
      <span><kbd>↵</kbd> open</span>
      <span><kbd>{prettyCombo('mod+enter')}</kbd> open in the editor</span>
      <span>{parsed.line ? `line ${parsed.line}` : 'name:42 goes to line 42'}</span>
    </p>
  </div>
</div>

<style>
  .qo-name { flex: none; max-width: 60%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .qo-dir { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; direction: rtl; text-align: left; font-size: 12px; }
  .qo-dir > span { unicode-bidi: isolate; }
  .qo-name b, .qo-dir b { color: var(--accent); font-weight: 600; }
  .qo-hint { flex: none; display: flex; gap: 14px; margin: 0; padding: 6px 14px 8px; border-top: 1px solid var(--border); }
</style>
