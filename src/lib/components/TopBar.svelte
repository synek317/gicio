<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { back, forward } from '../actions';
  import { inTauri } from '../api';
  import { pullRequestLabel } from '../pull-request-url';
  import { app } from '../state.svelte';
  import { settings } from '../app-settings.svelte';
  import PanelToggle from './PanelToggle.svelte';
  import { prettyCombo } from '../keymap';
  import { togglePalette } from '../palette.svelte';
  import { setLayout } from '../layout';
  import TopBarFinish from './TopBarFinish.svelte';

  const s = $derived(app.snap!);
  const repoName = $derived(s.repo.split(/[\\/]/).pop());
  const pr = $derived(s.pullRequest ?? null);
  const openPr = () => pr && (inTauri ? openUrl(pr.url) : window.open(pr.url, '_blank'));
</script>

<header class="topbar">
  <PanelToggle side="left" />
  <div class="seg">
    <button disabled={!app.history.length} onclick={back} title="Back (⌘[ or ⌘−)">←</button>
    <button disabled={!app.future.length} onclick={forward} title="Forward (⌘] or ⌘=)">→</button>
  </div>
  <strong class="brand">gicio</strong>
  {#if pr}
    <button class="ghost review-target" onclick={() => (app.reviewSettingsOpen = true)} title="{pr.url}, checked out in {s.repo}, against {s.baseCommit} (where it branched off). Click for the review settings: staging, AI, steps">
      <span class="repo">{pullRequestLabel(pr.url) ?? 'Pull request'}</span>
      <span class="pr-title">{pr.title ?? pr.url.replace(/^https?:\/\//, '').replace(/\/(pull|-\/merge_requests)\/\d+$/, '')}</span>
    </button>
    <button class="ghost" onclick={openPr} title="Open {pr.url} in the browser">↗</button>
  {:else}
    <button class="ghost review-target" onclick={() => (app.reviewSettingsOpen = true)} title="{s.repo} against {s.baseCommit}. Click for the review settings: base, staging, AI, steps">
      <span class="repo">{repoName}</span>
      <span class="muted">vs</span>
      <code>{s.baseRef === 'HEAD' ? 'HEAD (uncommitted)' : s.baseRef}</code>
    </button>
  {/if}
  <span class="spacer"></span>
  <div class="seg">
    <button class:active={app.layout === 'split'} onclick={() => setLayout('split')}>Split</button>
    <button class:active={app.layout === 'unified'} onclick={() => setLayout('unified')}>Unified</button>
  </div>
  <TopBarFinish />
  <button onclick={() => togglePalette(false)} title="All commands: review actions (start over, export, another repository…), AI, tools, shortcuts">Commands <kbd>{prettyCombo(settings.value.keybindings.palette?.[0] ?? 'mod+k')}</kbd></button>
  <button class="ghost" onclick={() => (settings.open = true)} title="Settings">⚙</button>
  <PanelToggle side="right" />
</header>
