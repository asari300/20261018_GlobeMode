<script lang="ts">
  // S388: 右下にこの UI を作っているフレームワークの名前と版。公式のロゴは同梱せず、頭文字の自作の図（doc/research/framework-logos-2026-12-02.md）
  import { version } from "svelte/package.json";
  import { inDesktop, inTauri } from "./tauri-backend";

  // Desktop は sidecar（ネイティブ）、Android の Tauri とブラウザは Worker の wasm（ADR-0023）
  const name = inDesktop() ? "Tauri + Svelte" : inTauri() ? "Tauri + Svelte · wasm" : "Svelte · wasm";
</script>

<footer class="fw" title={`フレームワーク: ${name}（Svelte ${version}）`} data-framework>
  <svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true">
    <rect width="16" height="16" rx="3" fill="currentColor" />
    <text x="8" y="12" text-anchor="middle" font-size="10" font-weight="700" font-family="sans-serif">S</text>
  </svg>
  {name} {version}
</footer>

<style>
  /* shortcut: 押す操作を下の要素に通す（試験と利用者のクリックを奪わない）ので title のツールチップは出ない。名前は文字で読める */
  .fw { position: fixed; right: .5rem; bottom: .375rem; display: flex; gap: .25rem; align-items: center; font: 12px system-ui, sans-serif; color: var(--muted); background: var(--bg); border: 1px solid var(--line); border-radius: 4px; padding: 1px 6px; pointer-events: none; z-index: 5; }
  .fw text { fill: var(--bg); }
  :global(body) { padding-bottom: 1.75rem; }
</style>
