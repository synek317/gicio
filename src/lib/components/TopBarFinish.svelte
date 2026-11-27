<script lang="ts">
  import { app } from '../state.svelte';

  /** The one way to wrap up: stage, commit or amend what is accepted, at any time. */
  const p = $derived(app.overall);
  const title = $derived(
    app.finished
      ? 'Everything is reviewed: stage, commit or amend it'
      : `Stage, commit or amend what is accepted so far (${p.accepted} of ${p.total} lines); you can keep reviewing afterwards`,
  );
</script>

<button class:primary={app.finished} onclick={() => (app.showFinish = true)} {title}>{app.snap?.stageMode === 'index' || app.finished ? 'Commit…' : 'Finish…'}</button>
