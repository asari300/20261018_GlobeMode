<script lang="ts">
  import { onMount } from 'svelte';
  import { label, type Variant } from '../lib/manifest.ts';
  import { init, setVariantTheme, store } from '../lib/store.svelte.ts';

  let { variants, base, pageBase }: { variants: Variant[]; base: string; pageBase: string } = $props(); // base: /variants/
  let ids = $state<string[]>([]);
  let width = $state(1024);
  let theme0 = $state(''); // ?theme= は開いたときの 1 回だけ。あとは postMessage
  let frames: (HTMLIFrameElement | undefined)[] = $state([]);

  onMount(() => {
    init();
    theme0 = store.variantTheme;
    const q = new URLSearchParams(location.search).get('ids')?.split(',').filter((id) => variants.some((v) => v.id === id)) ?? [];
    ids = q.length >= 2 ? q.slice(0, 4) : variants.slice(0, 2).map((v) => v.id);
  });
  $effect(() => history.replaceState(null, '', `?ids=${ids.join(',')}`)); // ids が変わるたびに URL を直す。リンクで共有できる
  const tell = (el?: HTMLIFrameElement) => el?.contentWindow?.postMessage({ type: 'gm-theme', theme: store.variantTheme }, '*');
  $effect(() => { store.variantTheme; frames.forEach(tell); });
  const file = (id: string) => variants.find((v) => v.id === id)!.file;
</script>

<div class="bar">
  <button aria-pressed={store.variantTheme === 'dark'} onclick={() => setVariantTheme(store.variantTheme === 'dark' ? 'light' : 'dark')}>
    明暗を同時に切り替え（今: {store.variantTheme === 'dark' ? '暗' : '明'}）
  </button>
  <span role="group" aria-label="1 案あたりの幅">
    {#each [1440, 1024, 390] as w}<button aria-pressed={width === w} onclick={() => (width = w)}>{w}</button>{/each}
  </span>
  <button disabled={ids.length >= 4} onclick={() => ids.push(variants.find((v) => !ids.includes(v.id))!.id)}>案を足す</button>
  <button disabled={ids.length <= 2} onclick={() => ids.pop()}>案を減らす</button>
</div>

<div class="row">
  {#each ids as _, i (i)}
    <section>
      <div class="head">
        <select aria-label={`${i + 1} 番目の案`} bind:value={ids[i]}>{#each variants as v}<option value={v.id}>{label(v)}</option>{/each}</select>
        <a href={`${pageBase}${ids[i]}/`}>採点へ</a>
      </div>
      {#if theme0}
        <div class="stage"><iframe bind:this={frames[i]} title={ids[i]} sandbox="allow-scripts" onload={(e) => tell(e.currentTarget)}
          src={`${base}${file(ids[i])}?theme=${theme0}`} style:width={`${width}px`}></iframe></div>
      {/if}
    </section>
  {/each}
</div>

<style>
  .bar { display: flex; flex-wrap: wrap; gap: 8px 14px; margin-bottom: 10px; align-items: center; }
  .row { display: flex; gap: 10px; overflow-x: auto; align-items: flex-start; }
  section { flex: 1 0 auto; }
  .head { display: flex; gap: 8px; margin-bottom: 4px; }
  .stage { overflow: auto; max-width: 100%; border: 1px solid var(--line); }
  iframe { height: 70vh; border: 0; display: block; background: #fff; }
</style>
