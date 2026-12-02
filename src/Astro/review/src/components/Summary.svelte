<script lang="ts">
  import { onMount } from 'svelte';
  import { label, type Manifest } from '../lib/manifest.ts';
  import { fromJson, fromMarkdown, toJson, toMarkdown } from '../lib/scoring.ts';
  import { axisMeans, ranking } from '../lib/view.ts';
  import { init, merge, store } from '../lib/store.svelte.ts';

  let { manifest, pageBase }: { manifest: Manifest; pageBase: string } = $props();
  let topN = $state(5);
  let paste = $state('');
  let message = $state('');
  onMount(init);

  const rank = $derived(ranking(manifest, store.scores));
  const means = $derived(axisMeans(manifest, store.scores));
  const md = $derived(toMarkdown(store.scores, manifest));
  const axisName = (id: string) => manifest.axes.find((a) => a.id === id)!.name;
  const f1 = (n: number | null) => (n === null ? '-' : n.toFixed(2));

  function download(name: string, text: string, type: string) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([text], { type }));
    a.download = name;
    a.click();
    URL.revokeObjectURL(a.href);
  }
  async function copy() {
    try { await navigator.clipboard.writeText(md); message = 'クリップボードへ写した'; } catch { message = '写せなかった。下の欄から選んで写してください'; }
  }
  // 読み込みは同じ id の採点を置き換える（読んだ表に無い案は触らない）
  function load(text: string) {
    try {
      if (text.trimStart().startsWith('{')) { const s = fromJson(text); merge(s); message = `JSON から ${Object.keys(s).length} 案を読んだ`; return; }
      const { scores, warnings } = fromMarkdown(text, manifest);
      merge(scores);
      message = `${Object.keys(scores).length} 案を読んだ。${warnings.join(' / ')}`;
    } catch (e) { message = `読めなかった: ${(e as Error).message}`; }
  }
  async function pick(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0];
    if (file) load(await file.text());
  }
</script>

<section>
  <h2>順位（1 軸あたりの平均点。採点済みの案だけ）</h2>
  <label>上位 <input type="number" min="1" max={manifest.variants.length} bind:value={topN} style:width="5em" /> 案</label>
  {#if rank.length === 0}
    <p class="muted">まだ採点がありません。</p>
  {:else}
    <table>
      <thead><tr><th>順位</th><th>案</th><th>配置</th><th>スタイル</th><th>平均</th><th>合計</th></tr></thead>
      <tbody>
        {#each rank.slice(0, Math.max(1, topN)) as r, i}
          <tr>
            <td>{i + 1}</td>
            <td><a href={`${pageBase}${r.variant.id}/`}>{r.variant.id}</a> {label(r.variant).slice(r.variant.id.length).trim()}</td>
            <td>{manifest.layouts.find((l) => l.id === r.variant.layout)?.name}</td>
            <td>{manifest.styles.find((s) => s.id === r.variant.style)?.name}</td>
            <td>{f1(r.mean)}</td><td>{r.total}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<section>
  <h2>軸ごとの平均</h2>
  <table>
    <thead><tr><th>軸</th><th>平均</th><th>採点した案</th></tr></thead>
    <tbody>{#each means as m}<tr><td>{axisName(m.axis)}</td><td>{f1(m.mean)}</td><td>{m.n}</td></tr>{/each}</tbody>
  </table>
</section>

<section>
  <h2>書き出しと読み込み</h2>
  <div class="bar">
    <button class="primary" onclick={() => download('scoring.md', md, 'text/markdown')}>scoring.md をダウンロード</button>
    <button onclick={copy}>Markdown をクリップボードへ</button>
    <button onclick={() => download('scoring.json', toJson(store.scores), 'application/json')}>JSON をダウンロード</button>
    <label>ファイルから読む <input type="file" accept=".md,.json,text/markdown,application/json" onchange={pick} /></label>
  </div>
  <label class="paste">貼り付けて読む（scoring.md の表か JSON。同じ id の採点は置き換わる）
    <textarea rows="4" bind:value={paste}></textarea>
  </label>
  <button onclick={() => load(paste)} disabled={!paste.trim()}>読み込む</button>
  <p role="status">{message}</p>
  <details open><summary>書き出す Markdown</summary><textarea readonly rows="12" aria-label="書き出す Markdown" value={md}></textarea></details>
</section>

<style>
  section { margin-bottom: 24px; }
  .bar { display: flex; flex-wrap: wrap; gap: 8px 12px; align-items: center; margin-bottom: 8px; }
  textarea { width: 100%; font-family: ui-monospace, monospace; font-size: 13px; }
  .paste { display: block; }
</style>
