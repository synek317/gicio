<script lang="ts">
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { inTauri } from '../api';

  /** What happened on the forge, with a link to the new request when there is one. */
  let { done, link }: { done: string[]; link: string | null } = $props();
  const open = (url: string) => (inTauri ? openUrl(url) : window.open(url, '_blank'));
</script>

<ul class="hand-back-done">
  {#each done as d, i (i)}<li>{d}</li>{/each}
</ul>
{#if link}
  <p><button class="link" onclick={() => open(link)}>{link}</button></p>
{/if}
