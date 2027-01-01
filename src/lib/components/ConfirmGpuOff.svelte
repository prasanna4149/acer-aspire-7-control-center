<script lang="ts">
  import { controls } from '../stores/controls.svelte';
  import { strings } from '../strings';
  import Dialog from './Dialog.svelte';
</script>

<Dialog open={!!controls.asking} title={strings.confirmTitle} yes={strings.confirmYes} onyes={() => controls.agree()} onclose={() => (controls.asking = null)}>
  <p>{strings.confirmText}</p>
</Dialog>
