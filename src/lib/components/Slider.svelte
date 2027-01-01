<script lang="ts">
  /** A value on a line. `text` says it in words, next to the line and for screen readers. */
  interface Props { label: string; hint?: string; min: number; max: number; step?: number; value: number; text: string; set: (value: number) => void; /** Called once the handle is let go. */ done?: () => void; disabled?: boolean; bare?: boolean }
  let { label, hint, min, max, step = 1, value, text, set, done, disabled = false, bare = false }: Props = $props();
  const id = $props.id();
  const share = $derived(((value - min) / (max - min)) * 100);
</script>

<label class={{ bare }}>
  <span class={{ sr: bare }}>{label}{#if hint}<small id="{id}-hint">{hint}</small>{/if}</span>
  <input type="range" {min} {max} {step} {value} {disabled} aria-label={label} aria-describedby={hint ? `${id}-hint` : undefined} aria-valuetext={text} style:--share="{share}%" oninput={(e) => set(e.currentTarget.valueAsNumber)} onchange={done} />
  {#if !bare}<b class="num">{text}</b>{/if}
</label>

<style>
  label { display: grid; grid-template-columns: minmax(110px, 1.1fr) minmax(90px, 1.6fr) 86px; align-items: center; gap: 14px; min-height: 52px; }
  .bare { display: block; min-height: 0; }
  small { display: block; font-size: 12px; line-height: 1.4; color: var(--muted); }
  b { font-size: 17px; text-align: right; white-space: nowrap; }
  input { appearance: none; display: block; width: 100%; height: 24px; background: none; cursor: pointer; }
  input:disabled { opacity: 0.4; cursor: default; }
  input::-webkit-slider-runnable-track { height: 6px; border-radius: 3px; background: linear-gradient(90deg, var(--accent) var(--share), var(--rail) var(--share)); }
  input::-webkit-slider-thumb { appearance: none; width: 10px; height: 20px; margin-top: -7px; border-radius: 2px; background: var(--text); transform: skewX(-18deg); }
  input:focus-visible { border-radius: var(--small); }
</style>
