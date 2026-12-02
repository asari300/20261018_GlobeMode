<script lang="ts">
  import { onMount } from 'svelte';
  import { readLocal, writeLocal } from '../lib/store.svelte.ts';

  type T = 'auto' | 'light' | 'dark';
  let theme = $state<T>('auto');
  onMount(() => { const v = readLocal('globe-review-theme'); theme = v === 'light' || v === 'dark' ? v : 'auto'; });

  function pick(t: T) {
    theme = t;
    writeLocal('globe-review-theme', t);
    if (t === 'auto') delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = t;
  }
  const opts: [T, string][] = [['auto', 'OS に合わせる'], ['light', '明'], ['dark', '暗']];
</script>

<div role="group" aria-label="画面の明暗">
  {#each opts as [v, label]}
    <button aria-pressed={theme === v} onclick={() => pick(v)}>{label}</button>
  {/each}
</div>
