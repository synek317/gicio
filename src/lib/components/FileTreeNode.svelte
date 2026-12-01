<script lang="ts">
  import { go, markKeys } from '../actions';
  import { openFileMenu } from '../file-menu.svelte';
  import { changedKeys } from '../keys';
  import { hunksProgress, progressState } from '../progress';
  import { progressIcons, progressTooltip } from '../progress-icon';
  import { app } from '../state.svelte';
  import type { TreeNode } from '../tree';
  import Self from './FileTreeNode.svelte';

  let { node, depth }: { node: TreeNode; depth: number } = $props();

  let open = $state(true);
  let row: HTMLElement | undefined = $state();
  const hunks = $derived(node.files.flatMap((f) => f.hunks));
  const p = $derived(hunksProgress(hunks, app.marks));
  const st = $derived(progressState(p));
  const keys = $derived(hunks.flatMap(changedKeys));
  const file = $derived(node.file);
  const active = $derived(!!file && app.view?.kind === 'file' && app.view.path === file.path);
  const paths = $derived(node.files.map((f) => f.path));
  const onScreen = $derived(paths.some((p) => app.onScreen[p]));
  const hovered = $derived(!!app.hoverPath && paths.includes(app.hoverPath));
  const current = $derived(!!app.currentFile && paths.includes(app.currentFile));
  const inStep = $derived(paths.some((p) => app.stepPaths.has(p)));

  // Follow the file being read: unfold its folders and keep its row visible.
  $effect(() => {
    if (!current) return;
    if (!file) open = true;
    else row?.scrollIntoView({ block: 'nearest' });
  });
</script>

<li class="tnode {st}">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="trow" bind:this={row} oncontextmenu={(e) => openFileMenu(e, node.path, !!file && file.status !== 'deleted')} class:active class:onscreen={onScreen} class:hovered class:instep={inStep} title={inStep && file ? 'Part of the current step' : undefined} style="padding-left:{depth * 12 + 4}px">
    {#if file}
      <button class="tname" onclick={() => go({ kind: 'file', path: file.path })} title={file.path}>
        <span class="qicon" title={progressTooltip(st, p)}>{progressIcons[st]}</span>
        <span class="status s-{file.status}">{file.status[0].toUpperCase()}</span>
        <span class="tlabel">{node.name}</span>
      </button>
    {:else}
      <button class="tname dir" onclick={() => (open = !open)}>
        <span class="qicon">{open ? '▾' : '▸'}</span><span class="tlabel">{node.name}/</span>
      </button>
    {/if}
    <span class="muted tcount">{file?.binary ? 'bin' : `${p.accepted + p.deferred}/${p.total}`}</span>
    {#if keys.length}
      <span class="factions">
        <button title="Accept everything here" onclick={() => markKeys(keys, 'accepted')}>✓</button>
        <button title="Put everything here off for later" onclick={() => markKeys(keys.filter((k) => app.marks.get(k) !== 'accepted'), 'deferred')}>⏸</button>
      </span>
    {/if}
  </div>
  {#if !file && open}
    <ul class="tree">{#each node.children as child (child.path)}<Self node={child} depth={depth + 1} />{/each}</ul>
  {/if}
</li>
