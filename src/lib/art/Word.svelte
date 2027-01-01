<script lang="ts">
  /**
   * A word written as wide as the container it is in. It leans like the logo and ends as an outline.
   * The letters rise one by one. Short words get more air.
   */
  let { text }: { text: string } = $props();
</script>

{#key text}
  <b aria-hidden="true" style:--length={text.length}>{#each text as letter, i (i)}<i style:--i={i}>{letter === ' ' ? '\u00a0' : letter}</i>{/each}</b>
{/key}

<style>
  b { --air: max(0em, calc(6.1em / var(--length) - 0.51em)); display: block; font: 600 min(14.6cqw, calc(172cqw / var(--length)), var(--tallest, 190px))/0.86 var(--font-num); letter-spacing: var(--air); text-indent: var(--air); text-align: center; text-transform: uppercase; white-space: nowrap; transform: skewX(-8deg); }
  i { display: inline-block; font-style: normal; text-indent: 0; color: transparent; background: linear-gradient(180deg, color-mix(in srgb, var(--accent) 30%, var(--text)) 10%, var(--accent) 42%, transparent 88%); background-clip: text; -webkit-text-stroke: 1px color-mix(in srgb, var(--accent) 50%, transparent); animation: rise 420ms calc(var(--i) * 26ms) var(--ease) backwards; }
  @keyframes rise { from { opacity: 0; transform: translateY(0.3em); } }
</style>
