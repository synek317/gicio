<script lang="ts">
  import { app } from '../state.svelte';

  /** The one way to wrap up: stage, commit or amend what is accepted, at any time; for a pull or
   *  merge request, approving it or handing the reviewer's changes to its author instead. */
  const p = $derived(app.overall);
  const pullRequest = $derived(!!app.snap?.pullRequest);
  const title = $derived(
    pullRequest
      ? 'Approve, post your changes as suggestions, or open a new request with them (asks before sending anything)'
      : app.finished
      ? 'Everything is reviewed: stage, commit or amend it'
      : `Stage, commit or amend what is accepted so far (${p.accepted} of ${p.total} lines); you can keep reviewing afterwards`,
  );
</script>

<button class:primary={app.finished} onclick={() => (app.showFinish = true)} {title}>{pullRequest ? 'Submit review…' : app.snap?.stageMode === 'index' || app.finished ? 'Commit…' : 'Finish…'}</button>
