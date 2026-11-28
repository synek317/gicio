<script lang="ts">
  import { panelVisible } from '../panels.svelte';
  import Conversations from './Conversations.svelte';

  /** The right panel: every conversation. The description of the change sits in the top bar. */
</script>

<aside class="threads" class:panel-hidden={!panelVisible('right')}>
  <Conversations />
</aside>
