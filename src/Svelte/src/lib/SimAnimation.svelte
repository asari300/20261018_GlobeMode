<!-- S386: 実行の結果のアニメーションの操作（時刻のスライダー・再生 / 一時停止・速さ）。選んだ行（row）を親へ返し、DynamicSelect の評価は親（DocsPanel → dynamic.ts）。
     キーボード: スライダーは矢印・Home・End、ボタンは Space・Enter。prefers-reduced-motion のときは自動で再生しない（最後の時刻を出す） -->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { rowAt } from "./dynamic";

  let { time, row = $bindable(0) }: { time: ArrayLike<number | null>; row?: number } = $props();
  const last = $derived(Math.max(0, time.length - 1));
  const t0 = $derived(Number(time[0] ?? 0));
  const t1 = $derived(Number(time[last] ?? 0));
  const SPEEDS = [0.25, 0.5, 1, 2, 4];
  let speed = $state(1); // ×1 は全体を 10 秒で
  let playing = $state(false);
  let frame = 0;
  let simT = 0;
  let prev = 0;

  const step = (now: number) => {
    simT += ((now - prev) / 1000) * speed * ((t1 - t0) / 10);
    prev = now;
    row = rowAt(time, simT);
    if (simT >= t1) { playing = false; return; }
    frame = requestAnimationFrame(step);
  };
  const play = () => {
    if (row >= last) row = 0; // 終わりからは頭へ戻して再生
    simT = Number(time[row] ?? t0);
    prev = performance.now();
    playing = true;
    frame = requestAnimationFrame(step);
  };
  const pause = () => { playing = false; cancelAnimationFrame(frame); };
  const toggle = () => (playing ? pause() : play());

  // 結果が来たら（この部品は結果ごとに作り直される）、動きを減らす設定でなければ頭から再生する
  const reduced = typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
  const end = untrack(() => time.length) - 1; // 作った時の結果の最後の行（結果ごとに作り直すので固定でよい）
  if (reduced || end <= 0) row = Math.max(0, end);
  else { row = 0; queueMicrotask(play); }
  onDestroy(pause);
</script>

<div class="anim" role="group" aria-label="結果のアニメーション" data-anim>
  <button type="button" aria-pressed={playing} onclick={toggle} data-anim-play>{playing ? "一時停止" : "再生"}</button>
  <input type="range" min="0" max={last} step="1" bind:value={row} oninput={pause} aria-label="結果の時刻" aria-valuetext={`t = ${Number(time[row] ?? 0).toPrecision(4)}`} data-anim-time />
  <output data-anim-t>t = {Number(time[row] ?? 0).toPrecision(4)}</output>
  <label>速さ <select bind:value={speed} data-anim-speed>{#each SPEEDS as s}<option value={s}>×{s}</option>{/each}</select></label>
</div>

<style>
  .anim { display: flex; flex-wrap: wrap; align-items: center; gap: .4rem; margin: .25rem 0; font-size: .85em; }
  input[type="range"] { flex: 1 1 8rem; min-width: 6rem; }
  output { min-width: 6.5em; font-variant-numeric: tabular-nums; }
  button, select { font: inherit; }
</style>
