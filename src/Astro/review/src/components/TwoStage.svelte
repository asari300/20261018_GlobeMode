<script lang="ts">
  // 2 段の採点: ①配置を 3 つ選ぶ（配置ごとの代表 1 案を並べる）→ ②選んだ配置の案をスタイルごとに採点する
  import { onMount } from 'svelte';
  import type { Manifest } from '../lib/manifest.ts';
  import { init, readLocal, writeLocal } from '../lib/store.svelte.ts';
  import ScorePad from './ScorePad.svelte';
  import Thumb from './Thumb.svelte';

  let { manifest, base, pageBase }: { manifest: Manifest; base: string; pageBase: string } = $props();
  const KEY = 'globe-review-picked-layouts';
  const PICKS = 3;
  let picked = $state<string[]>([]);
  let step = $state<1 | 2>(1);
  onMount(() => {
    init();
    try { picked = (JSON.parse(readLocal(KEY) ?? '[]') as unknown[]).filter((x): x is string => manifest.layouts.some((l) => l.id === x)).slice(0, PICKS); } catch { picked = []; }
    if (picked.length === PICKS) step = 2;
  });
  function toggle(id: string) {
    picked = picked.includes(id) ? picked.filter((x) => x !== id) : picked.length < PICKS ? [...picked, id] : picked;
    writeLocal(KEY, JSON.stringify(picked));
  }
  const rep = (lid: string) => manifest.variants.find((v) => v.layout === lid);
  const name = (id: string, list: { id: string; name: string }[]) => list.find((x) => x.id === id)?.name ?? id;
</script>

<ol class="steps">
  <li aria-current={step === 1 ? 'step' : undefined}><button aria-pressed={step === 1} onclick={() => (step = 1)}>① 配置を {PICKS} つ選ぶ</button></li>
  <li aria-current={step === 2 ? 'step' : undefined}><button aria-pressed={step === 2} disabled={picked.length < PICKS} onclick={() => (step = 2)}>② 選んだ配置のスタイルを採点する</button></li>
</ol>

{#if step === 1}
  <p>配置ごとの代表の 1 案です。気に入った配置を {PICKS} つ選びます（選んだ数: <output>{picked.length}</output> / {PICKS}）。</p>
  <ul class="cards">
    {#each manifest.layouts as l}
      {@const v = rep(l.id)}
      <li class:on={picked.includes(l.id)}>
        {#if v}<Thumb src={`${base}${v.file}`} title={`${l.name}の代表 ${v.id}`} />{/if}
        <div class="body">
          <label><input type="checkbox" checked={picked.includes(l.id)} disabled={!picked.includes(l.id) && picked.length >= PICKS} onchange={() => toggle(l.id)} /> <strong>{l.name}</strong></label>
          <div class="muted">{l.note}</div>
          {#if v}<a href={`${pageBase}${v.id}/`}>代表 {v.id} を大きく見る</a>{/if}
        </div>
      </li>
    {/each}
  </ul>
  <button class="primary" disabled={picked.length < PICKS} onclick={() => (step = 2)}>② へ進む</button>
{:else}
  {#each picked as lid}
    <h2>{name(lid, manifest.layouts)}</h2>
    <ul class="cards">
      {#each manifest.variants.filter((v) => v.layout === lid) as v}
        <li>
          <Thumb src={`${base}${v.file}`} title={v.id} />
          <div class="body">
            <a href={`${pageBase}${v.id}/`}><strong>{v.id}</strong> {name(v.style, manifest.styles)}</a>
            <ScorePad id={v.id} axes={manifest.axes} showCriteria={false} />
          </div>
        </li>
      {/each}
    </ul>
  {/each}
{/if}

<style>
  .steps { display: flex; gap: 8px; list-style: none; padding: 0; }
  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 12px; list-style: none; padding: 0; }
  .cards li { background: var(--panel); border: 2px solid var(--line); border-radius: 8px; overflow: hidden; }
  .cards li.on { border-color: var(--accent); }
  .body { padding: 8px 10px; }
</style>
