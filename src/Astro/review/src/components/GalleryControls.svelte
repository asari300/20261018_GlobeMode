<script lang="ts">
  // 一覧の絞り込み・並べ替えと点の表示。カードは Astro が静的に出した <li data-id>。ここは表示の切り替えだけを受け持つ
  import { onMount } from 'svelte';
  import type { Manifest } from '../lib/manifest.ts';
  import { total } from '../lib/scoring.ts';
  import { filterVariants, NO_FILTER, type Filter } from '../lib/view.ts';
  import { init, store } from '../lib/store.svelte.ts';

  let { manifest }: { manifest: Manifest } = $props();
  let f = $state<Filter>({ ...NO_FILTER });
  onMount(init);

  const tools = $derived([...new Set(manifest.variants.flatMap((v) => v.tools))].sort());
  const shown = $derived(filterVariants(manifest, store.scores, f));

  $effect(() => {
    const order = new Map(shown.map((v, i) => [v.id, i]));
    document.querySelectorAll<HTMLElement>('li[data-id]').forEach((li) => {
      const id = li.dataset.id!;
      li.hidden = !order.has(id);
      li.style.order = String(order.get(id) ?? 0);
      const t = total(store.scores[id], manifest);
      const b = li.querySelector('[data-badge]');
      if (b) b.textContent = t === null ? '未採点' : `${t} 点`;
    });
  });
</script>

<form class="bar" aria-label="絞り込み" onsubmit={(e) => e.preventDefault()}>
  <label>配置
    <select bind:value={f.layout}><option value="">すべて</option>{#each manifest.layouts as l}<option value={l.id}>{l.name}</option>{/each}</select>
  </label>
  <label>スタイル
    <select bind:value={f.style}><option value="">すべて</option>{#each manifest.styles as s}<option value={s.id}>{s.name}</option>{/each}</select>
  </label>
  <label>道具
    <select bind:value={f.tool}><option value="">すべて</option>{#each tools as t}<option value={t}>{t}</option>{/each}</select>
  </label>
  <label>採点
    <select bind:value={f.scored}><option value="all">すべて</option><option value="yes">済み</option><option value="no">未採点</option></select>
  </label>
  <label>並べ替え
    <select bind:value={f.sort}><option value="id">id 順</option><option value="total">合計点の高い順</option></select>
  </label>
  <output aria-live="polite">{shown.length} / {manifest.variants.length} 案</output>
</form>

<style>
  .bar { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; margin-bottom: 12px; }
  label { display: inline-flex; gap: 6px; align-items: center; }
</style>
