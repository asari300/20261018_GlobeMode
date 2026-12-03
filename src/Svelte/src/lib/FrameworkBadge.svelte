<script lang="ts">
  // S388: 右下にこの UI を作っているフレームワークの名前と版。S398: Svelte と WebAssembly は公式のロゴ（src/assets/logos/README.md。改変しない）。Tauri は許諾が要るので文字だけ
  import { version } from "svelte/package.json";
  import svelteLogo from "../assets/logos/svelte-logo.svg";
  import wasmIcon from "../assets/logos/webassembly-icon.svg";
  import { inDesktop, inTauri } from "./tauri-backend";

  // Desktop は sidecar（ネイティブ）、Android の Tauri とブラウザは Worker の wasm（ADR-0023）
  const wasm = !inDesktop();
  const name = inDesktop() ? "Tauri + Svelte" : inTauri() ? "Tauri + Svelte · wasm" : "Svelte · wasm";
  const label = `Built with ${name} (Svelte ${version})`;
</script>

<footer class="fw" title={label} aria-label={label} data-framework>
  <img src={svelteLogo} alt="" height="14" />
  <!-- S400: Tauri のロゴは利用条件が未確認なので、`tauri dev` の dev サーバが配るときだけ出る（import.meta.env.DEV。build では DEV が偽で、dist はロゴを要求しない。無ければ文字だけ） -->
  {#if import.meta.env.DEV && inTauri()}<img class="local" src="{import.meta.env.BASE_URL}__local-logos/tauri.svg" alt="" hidden onload={(e) => ((e.currentTarget as HTMLImageElement).hidden = false)} />{/if}
  {#if wasm}<img src={wasmIcon} alt="" height="14" />{/if}
  {name} {version}
</footer>

<style>
  /* shortcut: 押す操作を下の要素に通す（試験と利用者のクリックを奪わない）ので title のツールチップは出ない。名前は文字で読める */
  .fw { position: fixed; right: .5rem; bottom: .375rem; display: flex; gap: .25rem; align-items: center; font: 12px system-ui, sans-serif; color: var(--muted); background: var(--bg); border: 1px solid var(--line); border-radius: 4px; padding: 1px 6px; pointer-events: none; z-index: 5; }
  .fw img { height: 14px; width: auto; }
  .fw img.local { background: #fff; border-radius: 3px; padding: 1px 3px; }
  :global(body) { padding-bottom: 1.75rem; }
</style>
