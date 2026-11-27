<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { api, inTauri } from '../api';
  import { app } from '../state.svelte';

  /** Where the reviewer says what the change was supposed to do: typed, pasted or from a file. */
  let { value = $bindable(), id, disabled = false }: { value: string; id: string; disabled?: boolean } = $props();

  async function load() {
    const path = await open({ multiple: false });
    if (typeof path !== 'string') return;
    try {
      value = await api.readFile(path);
    } catch (e) {
      app.toast(String(e), 'error');
    }
  }
</script>

<textarea {id} {disabled} class="intent-text" bind:value rows="4" placeholder={disabled ? 'Not used without an AI.' : 'The task, the prompt you gave the agent or the issue. If this stays empty, the commit messages of the change are used, if there are any.'}></textarea>
{#if inTauri}<button class="ghost small intent-load" {disabled} onclick={load}>Load from file…</button>{/if}
