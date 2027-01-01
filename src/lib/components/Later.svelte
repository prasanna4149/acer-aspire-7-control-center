<script lang="ts">
  import Info from '@lucide/svelte/icons/info';
  /** Says plainly what a page cannot do yet. */
  let { text }: { text: string } = $props();
</script>

<p><Info size={15} strokeWidth={1.8} />{text}</p>

<style>
  p { display: flex; align-items: center; gap: 8px; font-size: 12.5px; color: var(--muted); }
</style>
