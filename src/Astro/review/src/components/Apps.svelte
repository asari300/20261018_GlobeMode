<script lang="ts">
  // 各 UI の一覧。URL が応答していれば iframe で開き、応答しなければ起動のコマンドを出す（localhost だけ）
  import { onMount } from 'svelte';
  import { APPS, isLocal, type App } from '../lib/apps.ts';

  let alive = $state<Record<string, boolean | undefined>>({});
  let open = $state<string | null>(null);
  const apps = APPS.filter((a) => isLocal(a.url));

  async function probe(a: App) {
    alive[a.id] = undefined;
    const ctl = new AbortController();
    const timer = setTimeout(() => ctl.abort(), 1500);
    try { await fetch(a.url, { mode: 'no-cors', signal: ctl.signal }); alive[a.id] = true; } catch { alive[a.id] = false; } // no-cors は中身を読めないが、応答の有無は分かる
    clearTimeout(timer);
  }
  onMount(() => apps.forEach(probe));
  const copy = (t: string) => navigator.clipboard?.writeText(t).catch(() => {});
</script>

<p class="muted">応答を確かめるのは localhost だけです。起動は各行のコマンドを、リポジトリのルートからその「場所」で実行します（詳しくは doc/web-apps.md の 5 章）。</p>
<table>
  <thead><tr><th>名前</th><th>フレームワーク</th><th>場所</th><th>起動</th><th>URL</th><th>状態</th></tr></thead>
  <tbody>
    {#each apps as a}
      <tr data-app={a.id}>
        <td>{a.name}</td><td>{a.framework}</td><td><code>{a.dir}</code></td>
        <td><code>{a.command}</code> <button onclick={() => copy(a.command)} aria-label={`${a.name} の起動コマンドを写す`}>写す</button></td>
        <td><code>{a.url}</code></td>
        <td>
          {#if alive[a.id] === undefined}確認中…
          {:else if alive[a.id]}<button onclick={() => (open = open === a.id ? null : a.id)} aria-pressed={open === a.id}>応答あり: 開く</button>
          {:else}未起動 <button onclick={() => probe(a)}>再確認</button>{/if}
        </td>
      </tr>
      {#if open === a.id && alive[a.id]}
        <tr><td colspan="6">
          <!-- 別の origin（別のポート）なので allow-same-origin を付けても、このレビュー画面の保存には触れない -->
          <iframe title={a.name} src={a.url} sandbox="allow-scripts allow-same-origin allow-forms"></iframe>
        </td></tr>
      {/if}
    {/each}
  </tbody>
</table>

<style>
  iframe { width: 100%; height: 70vh; border: 1px solid var(--line); background: #fff; }
  code { font-size: 12px; word-break: break-all; }
</style>
