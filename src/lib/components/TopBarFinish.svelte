<script lang="ts">
  import { app } from '../state.svelte';

  /** The one way to wrap up: stage, commit or amend what is accepted, at any time; for a pull or
   *  merge request, a verdict and pushing the reviewer's changes instead. */
  const p = $derived(app.overall);
  const pullRequest = $derived(!!app.snap?.pullRequest);
  const title = $derived(
    pullRequest
      ? 'Approve or request changes, and push your changes to the request or to a new branch (asks before sending anything)'
      : app.finished
      ? 'Everything is reviewed: stage, commit or amend it'
      : `Stage, commit or amend what is accepted so far (${p.accepted} of ${p.total} lines); you can keep reviewing afterwards`,
  );
</script>

<button class:primary={app.finished} onclick={() => (app.showFinish = true)} {title}>{pullRequest ? 'Submit review…' : app.snap?.stageMode === 'index' || app.finished ? 'Commit…' : 'Finish…'}</button>
