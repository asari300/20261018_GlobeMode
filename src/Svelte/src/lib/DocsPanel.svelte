<!-- S232: 説明（Documentation）のパネル。HTML は信用せず、sanitize が白リストで組み直した木を要素と文字列として描く（{@html} は使わない） -->
<script lang="ts">
  import type { Anim3d, Diagram, Documentation, Icon } from "./backend";
  import DiagramView from "./DiagramView.svelte";
  import IconView from "./IconView.svelte";
  import SimAnimation from "./SimAnimation.svelte";
  import { animateDiagram, animateIcon, hasDynamic, lookupRows } from "./dynamic";
  import { sanitize, type Safe } from "./html-sanitize";
  import type { Columns } from "./plot/csv";

  let { doc, icon = null, diagram = null, anim = null, shapes3d = null, onJump, onParams, onMove, onConnect, onAdd, onDelete, onWaypoint, onAddWaypoint }: { doc: Documentation | null; icon?: Icon | null; diagram?: Diagram | null; anim?: { model: string; columns: Columns } | null; shapes3d?: Anim3d | null; onJump?: (line: number) => void; onParams?: (part: string) => void; onMove?: (part: string, dx: number, dy: number) => Promise<boolean>; onConnect?: (from: string, to: string, points: [number, number][]) => Promise<boolean>; onAdd?: (type: string, x: number, y: number) => Promise<boolean>; onDelete?: (what: { part: string } | { from: string; to: string }) => Promise<boolean>; onWaypoint?: (from: string, to: string, index: number, dx: number, dy: number) => Promise<boolean>; onAddWaypoint?: (from: string, to: string, index: number, x: number, y: number, ends: [[number, number], [number, number]]) => Promise<boolean> } = $props();
  let picked = $state<"docs" | "diagram" | "3d">("docs"); // S245: 説明と図のタブ。S395: 3D のタブ（実行した結果に Shape があるときだけ）
  const has3d = $derived(!!(anim && shapes3d && shapes3d.bodies.length));
  const tab = $derived(picked === "3d" && !has3d ? "docs" : picked); // 本文を変えるなどで結果が外れたら説明へ戻る
  const info = $derived(doc ? sanitize(doc.info) : []);
  const revisions = $derived(doc ? sanitize(doc.revisions) : []);
  // S386: 実行のあと、実行したモデルの図・アイコンに DynamicSelect があれば、選んだ時刻の結果で描き直す（anim は本文を変えると親が null にする）
  let row = $state(0);
  const rows = $derived(anim ? lookupRows(anim.columns.names, anim.columns.data) : null);
  const animDiagram = $derived(rows && diagram?.class === anim!.model && hasDynamic([...diagram.shapes, ...diagram.parts.flatMap((p) => p.shapes)]));
  const animIcon = $derived(rows && icon?.class === anim!.model && hasDynamic(icon.shapes));
  const showAnim = $derived(tab === "3d" ? has3d : tab === "diagram" ? animDiagram : animIcon);
  const diagramFrame = $derived(animDiagram ? animateDiagram(diagram!, rows!(row)) : null);
  const iconFrame = $derived(animIcon ? animateIcon(icon!, rows!(row)) : null);
</script>

{#snippet nodes(list: Safe[])}
  {#each list as n}
    {#if typeof n === "string"}{n}
    {:else if n.tag === "br" || n.tag === "hr"}<svelte:element this={n.tag} />
    {:else if n.tag === "a"}<a href={n.href} target="_blank" rel="noopener noreferrer">{@render nodes(n.children)}</a>
    {:else}<svelte:element this={n.tag}>{@render nodes(n.children)}</svelte:element>{/if}
  {/each}
{/snippet}

<aside class="docs" class:wide={tab === "diagram" || tab === "3d"} aria-label="説明" data-docs>
  <div class="tabs" role="group" aria-label="パネルの表示">
    <button aria-pressed={tab === "docs"} onclick={() => (picked = "docs")}>説明</button>
    <button aria-pressed={tab === "diagram"} data-tab-diagram onclick={() => (picked = "diagram")}>図</button>
    <button aria-pressed={tab === "3d"} data-tab-3d disabled={!has3d} title={has3d ? "" : "MultiBody の Shape がある結果を実行すると使える"} onclick={() => (picked = "3d")}>3D</button>
  </div>
  {#if showAnim && anim}{#key anim}<SimAnimation time={anim.columns.data[0]} bind:row />{/key}{/if}
  {#if tab === "3d" && shapes3d && anim}
  {#key anim}{#await import("./MultiBody3d.svelte") then { default: View3d }}<View3d shapes={shapes3d} data={anim.columns.data} {row} />{/await}{/key}
  {:else if tab === "diagram"}
  <DiagramView {diagram} frame={diagramFrame} {onJump} {onParams} {onMove} {onConnect} {onAdd} {onDelete} {onWaypoint} {onAddWaypoint} />
  {:else}
  <IconView {icon} frame={iconFrame} />
  {#if doc}<p class="cls"><code>{doc.class}</code></p>{/if}
  {#if info.length}
    <div class="body" data-docs-info>{@render nodes(info)}</div>
  {:else}
    <p class="empty" data-docs-empty>Documentation が無い</p>
  {/if}
  {#if revisions.length}<details><summary>改訂履歴</summary><div class="body" data-docs-revisions>{@render nodes(revisions)}</div></details>{/if}
  {/if}
</aside>

<style>
  .docs { flex: 0 0 16rem; height: 16rem; overflow: auto; border: 1px solid var(--border); padding: 0 .5rem; font-size: .9em; overflow-wrap: anywhere; }
  .docs.wide { flex-basis: 30rem; height: 22rem; display: flex; flex-direction: column; }
  .tabs { display: flex; gap: .25rem; margin: .25rem 0; }
  .tabs button { font: inherit; padding: .1rem .5rem; }
  .tabs button[aria-pressed="true"] { font-weight: bold; border-color: var(--accent); }
  .docs.wide :global(.diagram) { flex: 1; min-height: 0; }
  .cls, .empty { margin: .25rem 0; color: var(--muted); }
  .body :global(a) { color: var(--accent); }
  .body :global(pre) { white-space: pre-wrap; background: var(--hover); padding: .25rem; }
  .body :global(table) { border-collapse: collapse; }
  .body :global(td), .body :global(th) { border: 1px solid var(--line); padding: .1rem .3rem; }
  @media (max-width: 600px) {
    .docs { flex: none; height: 10rem; }
  }
</style>
