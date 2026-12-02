<script lang="ts">
  // 縮小した iframe。client:visible で、画面に入ってから初めて読む（案の HTML は信頼しないので sandbox は allow-scripts だけ）
  let { src, title }: { src: string; title: string } = $props();
  let w = $state(320);
</script>

<div class="thumb" bind:clientWidth={w}>
  <iframe {src} {title} sandbox="allow-scripts" loading="lazy" tabindex="-1" scrolling="no"
    style:transform={`scale(${w / 1440})`}></iframe>
</div>

<style>
  .thumb { position: relative; aspect-ratio: 16 / 10; overflow: hidden; background: #fff; border-bottom: 1px solid var(--line); }
  iframe { position: absolute; left: 0; top: 0; width: 1440px; height: 900px; border: 0; transform-origin: 0 0; pointer-events: none; }
</style>
