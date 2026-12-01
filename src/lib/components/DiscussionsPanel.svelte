<script lang="ts">
  import { panelVisible } from '../panels.svelte';
  import Discussions from './Discussions.svelte';

  /** The right panel: every discussion. The description of the change sits in the top bar. */
</script>

<aside class="discussions-panel" class:panel-hidden={!panelVisible('right')}>
  <Discussions />
</aside>
