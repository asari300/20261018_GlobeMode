<script lang="ts">
  // 評価軸ごとの 1〜5 点。キーボードは Viewer が受ける（↑↓ で軸、1〜5 で点、0 で消す）
  import type { Axis } from '../lib/manifest.ts';
  import { MAX_SCORE } from '../lib/scoring.ts';
  import { setScore, store } from '../lib/store.svelte.ts';

  let { id, axes, active = -1, showCriteria = true, onactivate }: { id: string; axes: Axis[]; active?: number; showCriteria?: boolean; onactivate?: (i: number) => void } = $props();
</script>

<div class="pad">
  {#each axes as a, i}
    <div class="axis" class:active={i === active} role="group" aria-label={a.name}>
      <div class="name"><strong>{a.name}</strong>{#if showCriteria}<span class="muted"> {a.criteria}</span>{/if}</div>
      <div class="btns">
        {#each Array.from({ length: MAX_SCORE }, (_, k) => k + 1) as n}
          <button aria-pressed={store.scores[id]?.scores[a.id] === n} aria-label={`${a.name} ${n} 点`}
            onclick={() => { onactivate?.(i); setScore(id, a.id, store.scores[id]?.scores[a.id] === n ? null : n); }}>{n}</button>
        {/each}
      </div>
    </div>
  {/each}
</div>

<style>
  .axis { padding: 6px 8px; border: 1px solid transparent; border-radius: 6px; margin-bottom: 4px; }
  .axis.active { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, transparent); }
  .btns { display: flex; gap: 4px; margin-top: 2px; }
  .btns button { min-width: 2.2em; }
  .name { font-size: 0.9rem; }
  .name span { display: block; }
</style>
