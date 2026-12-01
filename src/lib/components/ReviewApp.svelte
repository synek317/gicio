<script lang="ts">
  import ChangeView from './ChangeView.svelte';
  import ChunkView from './ChunkView.svelte';
  import FindBar from './FindBar.svelte';
  import FileView from './FileView.svelte';
  import PanelResizer from './PanelResizer.svelte';
  import RefsView from './RefsView.svelte';
  import Sidebar from './Sidebar.svelte';
  import StatusBar from './StatusBar.svelte';
  import DiscussionsPanel from './DiscussionsPanel.svelte';
  import TopBar from './TopBar.svelte';
  import { find } from '../find.svelte';
  import { panelColumn, panelVisible, trackWindowWidth } from '../panels.svelte';
  import { maximize, trackFocusedPanel } from '../panel-maximize.svelte';
  import { app } from '../state.svelte';
  import { runBackgroundChecks } from '../background-checks';
  import { fitReviewWindow } from '../window-size';

  const v = $derived(app.view);
  fitReviewWindow();
  let windowWidth = $state(window.innerWidth);
  $effect(() => trackWindowWidth(windowWidth));
  $effect(() => trackFocusedPanel());

  $effect(() => {
    if (app.snap) runBackgroundChecks(app.snap);
  });

  // Say when an AI review is done; its conclusions wait at the top of To do.
  let lastConclusions = app.snap?.aiConclusions;
  $effect(() => {
    const c = app.snap?.aiConclusions;
    if (c && c !== lastConclusions && (c.text !== lastConclusions?.text || c.title !== lastConclusions?.title)) {
      app.toast(`${c.title} is done: ${c.findings} finding${c.findings === 1 ? '' : 's'}. Its conclusions are at the top of To do.`, 'info', 10000);
    }
    lastConclusions = c;
  });

  // Offer to wrap up when the last change gets accepted (not when an already finished review opens).
  let wasFinished = app.finished;
  $effect(() => {
    const finished = app.finished;
    if (finished && !wasFinished) app.showFinish = true;
    wasFinished = finished;
  });
</script>

<svelte:window bind:innerWidth={windowWidth} />

<div class="app layout-{app.layout}" class:max-main={maximize.panel === 'main'} class:max-right={maximize.panel === 'right'} style:--left-panel={panelColumn('left')} style:--right-panel={panelColumn('right')}>
  <TopBar />
  <Sidebar />
  {#if panelVisible('left')}<PanelResizer side="left" />{/if}
  <main id="diff-scroll" class="main" class:no-scroll={v?.kind === 'source'}>
    {#if v?.kind === 'source'}
      {#key `${v.absPath}#${app.fileRev}`}<FileView absPath={v.absPath} repoPath={v.repoPath} line={v.line} col={v.col ?? null} len={v.len ?? 0} title={v.title} />{/key}
    {:else if v?.kind === 'change'}
      <ChangeView id={v.id} />
    {:else if v?.kind === 'refs'}
      <RefsView title={v.title} locs={v.locs} />
    {:else if app.snap?.files.length}
      <ChunkView />
    {:else}
      <div class="empty"><h2>No changes</h2><p class="muted">The working tree matches the base revision.</p></div>
    {/if}
  </main>
  {#if find.open}<FindBar />{/if}
  <DiscussionsPanel />
  {#if panelVisible('right')}<PanelResizer side="right" />{/if}
  <StatusBar />
</div>
