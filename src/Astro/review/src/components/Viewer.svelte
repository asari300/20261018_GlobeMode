<script lang="ts">
  import { onMount } from 'svelte';
  import { label, type Axis, type Variant } from '../lib/manifest.ts';
  import { MAX_SCORE, total } from '../lib/scoring.ts';
  import { init, setMemo, setScore, setVariantTheme, store } from '../lib/store.svelte.ts';
  import ScorePad from './ScorePad.svelte';

  type Props = { variant: Variant; layoutName: string; styleName: string; src: string; axes: Axis[]; prev: string | null; next: string | null; home: string };
  let { variant, layoutName, styleName, src, axes, prev, next, home }: Props = $props();

  let frame: HTMLIFrameElement | undefined = $state();
  let width = $state(1440);
  let active = $state(0);
  let theme0 = $state(''); // iframe の ?theme= は開いたときの 1 回だけ。あとは postMessage（src を変えると読み直してしまう）
  onMount(() => { init(); theme0 = store.variantTheme; });

  const memo = $derived(store.scores[variant.id]?.memo ?? '');
  const sum = $derived(total(store.scores[variant.id], { axes }));
  const tell = () => frame?.contentWindow?.postMessage({ type: 'gm-theme', theme: store.variantTheme }, '*'); // sandbox のため origin は不透明。* で送る（中身は明暗の文字列だけ）
  $effect(() => { store.variantTheme; tell(); });

  function onkey(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (t.closest('input, textarea, select') || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key === 'ArrowLeft' && prev) location.href = prev;
    else if (e.key === 'ArrowRight' && next) location.href = next;
    else if (e.key === 'ArrowDown') (active = (active + 1) % axes.length, e.preventDefault());
    else if (e.key === 'ArrowUp') (active = (active + axes.length - 1) % axes.length, e.preventDefault());
    else if (/^[1-5]$/.test(e.key)) setScore(variant.id, axes[active].id, Number(e.key));
    else if (e.key === '0' || e.key === 'Backspace') setScore(variant.id, axes[active].id, null);
    else if (e.key === 't') setVariantTheme(store.variantTheme === 'dark' ? 'light' : 'dark');
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="top">
  <a href={home}>← 一覧</a>
  <h1>{label(variant)}</h1>
  <span class="muted">{layoutName} / {styleName} / {variant.tools.join('・')}</span>
</div>

<div class="grid">
  <section aria-label="案の表示">
    <div class="bar">
      <a href={prev ?? undefined} aria-disabled={!prev}>← 前（←）</a>
      <a href={next ?? undefined} aria-disabled={!next}>次（→） →</a>
      <button aria-pressed={store.variantTheme === 'dark'} onclick={() => setVariantTheme(store.variantTheme === 'dark' ? 'light' : 'dark')}>
        案の明暗: {store.variantTheme === 'dark' ? '暗' : '明'}（t）
      </button>
      <span role="group" aria-label="画面幅">
        {#each [1440, 1024, 390] as w}<button aria-pressed={width === w} onclick={() => (width = w)}>{w}</button>{/each}
      </span>
    </div>
    <div class="stage">
      {#if theme0}
        <iframe bind:this={frame} title={variant.title} src={`${src}?theme=${theme0}`} sandbox="allow-scripts" onload={tell}
          style:width={`${width}px`}></iframe>
      {/if}
    </div>
  </section>

  <aside aria-label="採点">
    <h2>採点 <span class="muted">合計 {sum ?? '-'} / {axes.length * MAX_SCORE}</span></h2>
    <p class="muted">↑↓ で軸を選び、1〜5 で点、0 で消す。</p>
    <ScorePad id={variant.id} {axes} {active} onactivate={(i) => (active = i)} />
    <label class="memo">メモ
      <textarea rows="4" value={memo} oninput={(e) => setMemo(variant.id, e.currentTarget.value)}></textarea>
    </label>
  </aside>
</div>

<style>
  .top { display: flex; flex-wrap: wrap; gap: 4px 16px; align-items: baseline; }
  .grid { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 16px; align-items: start; }
  @media (max-width: 900px) { .grid { grid-template-columns: 1fr; } }
  .bar { display: flex; flex-wrap: wrap; gap: 8px 12px; align-items: center; margin-bottom: 8px; }
  a[aria-disabled='true'] { color: var(--muted); pointer-events: none; }
  .stage { overflow: auto; border: 1px solid var(--line); background: var(--panel); }
  iframe { height: 78vh; border: 0; display: block; background: #fff; }
  aside { background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 8px 12px; }
  h2 { font-size: 1.05rem; margin: 4px 0; }
  .memo { display: block; margin-top: 8px; }
  textarea { width: 100%; }
</style>
