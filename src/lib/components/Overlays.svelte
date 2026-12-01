<script lang="ts">
  import { activityLog } from '../activity-log.svelte';
  import { settings } from '../app-settings.svelte';
  import ActivityLog from './ActivityLog.svelte';
  import SessionsView from './SessionsView.svelte';
  import { storedSessions } from '../stored-sessions.svelte';
  import SettingsModal from './SettingsModal.svelte';
  import BlankLinesPrompt from './BlankLinesPrompt.svelte';
  import RenameDialog from './RenameDialog.svelte';
  import LspPrompt from './LspPrompt.svelte';
  import FinishDialog from './FinishDialog.svelte';
  import PullRequestFinishDialog from './PullRequestFinishDialog.svelte';
  import CommandPalette from './CommandPalette.svelte';
  import ReviewSettingsModal from './ReviewSettingsModal.svelte';
  import ReplanDialog from './ReplanDialog.svelte';
  import DescriptionModal from './DescriptionModal.svelte';
  import { palette } from '../palette.svelte';
  import QuickOpen from './QuickOpen.svelte';
  import { quickOpen } from '../quick-open.svelte';
  import { keepHover, leaveCode, lspPromptShown } from '../lsp';
  import { renderMarkdown } from '../markdown';
  import { app } from '../state.svelte';
  import ContextMenu from './ContextMenu.svelte';
  import FileMenu from './FileMenu.svelte';
  import FilePathDialog from './FilePathDialog.svelte';
  import { fileMenu } from '../file-menu.svelte';
  import NoticePopups from './NoticePopups.svelte';
  import { untrack } from 'svelte';

  /** A dialog opened (e.g. by a shortcut) closes the context menu, which would else sit over it. */
  const dialogOpen = $derived(settings.open || storedSessions.open || !!app.blankPrompt || !!app.rename || lspPromptShown() || app.showFinish || app.reviewSettingsOpen || app.replanOpen || app.descriptionOpen || palette.open || quickOpen.open || !!fileMenu.dialog);
  $effect(() => {
    if (dialogOpen) untrack(() => (app.menu = fileMenu.open = null));
  });
</script>

{#if app.hover}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="hover-card md"
    style="left:{Math.min(app.hover.x + 8, window.innerWidth - 620)}px; top:{app.hover.y + 16}px"
    onmouseenter={keepHover}
    onmouseleave={leaveCode}
  >
    {@html renderMarkdown(app.hover.text)}
  </div>
{/if}

{#if app.menu}<ContextMenu />{/if}
{#if fileMenu.open && app.snap}<FileMenu />{/if}
{#if fileMenu.dialog && app.snap}<FilePathDialog />{/if}
{#if activityLog.open}<ActivityLog />{/if}

{#if settings.open}<SettingsModal />{/if}
{#if storedSessions.open}<SessionsView />{/if}
{#if app.blankPrompt}<BlankLinesPrompt />{/if}
{#if app.rename}<RenameDialog />{/if}
{#if lspPromptShown()}<LspPrompt />{/if}
{#if app.showFinish && app.snap}{#if app.snap.pullRequest}<PullRequestFinishDialog />{:else}<FinishDialog />{/if}{/if}
{#if app.reviewSettingsOpen && app.snap}<ReviewSettingsModal close={() => (app.reviewSettingsOpen = false)} />{/if}
{#if app.replanOpen && app.snap}<ReplanDialog close={() => (app.replanOpen = false)} />{/if}
{#if app.descriptionOpen && app.snap}<DescriptionModal />{/if}
{#if palette.open && app.snap}<CommandPalette />{/if}
{#if quickOpen.open && app.snap}<QuickOpen />{/if}

<NoticePopups />
