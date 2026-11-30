<script lang="ts">
  /** The last look before gicio acts on the forge: every step, in order. */
  let { steps, host }: { steps: string[]; host: string } = $props();
</script>

<div class="hand-back-confirm">
  <p><strong>gicio will now do this on {host}.</strong> Others will see it, and gicio cannot undo it.</p>
  <ol>
    {#each steps as s, i (i)}<li>{s}</li>{/each}
  </ol>
</div>
