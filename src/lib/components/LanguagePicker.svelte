<script lang="ts">
  import { languageOptions } from '../languages';
  import PickerColumn from './PickerColumn.svelte';
  import PickerField from './PickerField.svelte';

  /** The language the AI writes in: one of the usual ones, or any other typed in. */
  let { value = $bindable() }: { value: string } = $props();
  const options = languageOptions().map((l) => ({ value: l, label: l }));
</script>

<PickerField title="The AI writes in {value}">
  {#snippet summary()}{value}{/snippet}
  {#snippet panel()}
    <PickerColumn heading="AI writes in" {options} {value} pick={(v) => (value = v)} other="other language…" />
  {/snippet}
</PickerField>
