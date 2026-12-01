<script lang="ts">
  /** Whether the AI may edit files when it answers in this discussion: a small switch in the line of
   *  the discussion box, its meaning in the tooltip. */
  let { checked = $bindable() }: { checked: boolean } = $props();
</script>

<label
  class="toggle ai-edit-toggle"
  class:on={checked}
  title="AI may edit code: {checked ? 'on' : 'off'}.&#10;On: when you ask for a change (or the AI finds a real bug while answering), it edits files in your working tree right away. It never commits. The diff and the queue update afterwards.&#10;Off: the AI only answers and does not touch any file."
>
  <input type="checkbox" bind:checked aria-label="AI may edit code" /> <span aria-hidden="true">✎</span> AI edits
</label>
