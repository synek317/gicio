<script lang="ts">
  import { onMount } from 'svelte';
  import { api, onJobs, onSession, onWorktreeChanged } from '$lib/api';
  import { updateJobs } from '$lib/retry';
  import { handleKey } from '$lib/hotkeys';
  import { handleMouseNav } from '$lib/mouse-nav';
  import { pollLspStatus } from '$lib/lsp';
  import { handlePathLinks } from '$lib/path-links';
  import { app } from '$lib/state.svelte';
  import Overlays from '$lib/components/Overlays.svelte';
  import ReviewApp from '$lib/components/ReviewApp.svelte';
  import StartScreen from '$lib/components/StartScreen.svelte';
  import { settings } from '$lib/app-settings.svelte';
  import { applyTheme } from '$lib/themes/theme.svelte';
  import { macTitleBar } from '$lib/title-bar';

  let ready = $state(false);
  settings.load().then(() => (ready = true));

  onMount(() => {
    const offTheme = applyTheme();
    const off = onSession((s) => app.snap && app.applySnapshot(s));
    const stop = pollLspStatus();
    const offPathLinks = handlePathLinks();
    const offMouseNav = handleMouseNav();
    const offJobs = onJobs(updateJobs, (id, line) => app.jobLog(id, line));
    api.listJobs().then(updateJobs).catch(() => {});
    const offDisk = onWorktreeChanged((files) => {
      const list = files.slice(0, 3).join(', ') + (files.length > 3 ? ` and ${files.length - 3} more` : '');
      app.toast(`Changed on disk: ${list}. The diff is updated; new code is in a step at the end.`, 'info', 6000);
    });
    return () => {
      offTheme();
      off();
      offJobs();
      offDisk();
      offPathLinks();
      offMouseNav();
      stop();
    };
  });
</script>

<svelte:window onkeydown={handleKey} />

{#if !ready}{:else if app.snap}<ReviewApp />{:else}<StartScreen />{/if}
<!-- Without the macOS title bar, the start screen keeps a strip at the top to drag the window by. -->
{#if macTitleBar && !app.snap}<div class="window-drag" data-tauri-drag-region></div>{/if}
<Overlays />
