<!-- S395: MultiBody の 3D のアニメーション。Shape の一覧と shapeType は Rust（Backend.anim3d）、ここは結果の列の値から姿勢を出して three.js で描くだけ（ADR-0043）。
     three.js は 3D のタブを開いたときだけ動的に読む。タブを離れると部品ごと破棄し、geometry・material・renderer を解放する。
     時刻は SimAnimation（親の DocsPanel が持つ row）と共有。カメラは軌道の操作（ドラッグで回す・ホイールで拡大・矢印キーで動かす）、上方向は y。 -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Anim3d } from "./backend";
  import { bodyPose, bounds, kindOf, poseMatrix, substituted, type Kind } from "./anim3d";
  import { cssVar, theme } from "../theme.svelte";

  let { shapes, data, row }: { shapes: Anim3d; data: ArrayLike<number | null>[]; row: number } = $props();
  let host: HTMLDivElement;
  let failed = $state(""); // WebGL が使えない・読み込みに失敗したときの文
  let ready = $state(false);
  let pos = $state(""); // 試験用: 全部の Shape の位置（「x,y,z;」を並べる。見えない形は空）
  const sub = $derived(Object.entries(substituted(shapes.bodies)).map(([k, n]) => `${k} ${n}`).join("・"));
  let draw: (() => void) | undefined;
  let restyle: (() => void) | undefined;

  const colAt = (r: number) => (i: number) => Number(data[i]?.[r] ?? NaN);

  // 時刻が変わる・配色が変わる: 再描画
  $effect(() => { row; draw?.(); });
  $effect(() => { theme.dark; restyle?.(); });

  onMount(() => {
    let dispose = () => {};
    let gone = false;
    (async () => {
      try {
        const T = await import("three");
        const { OrbitControls } = await import("three/addons/controls/OrbitControls.js");
        if (gone) return;
        const canvas = document.createElement("canvas");
        let renderer;
        try { renderer = new T.WebGLRenderer({ canvas, antialias: true, alpha: true, preserveDrawingBuffer: true }); }
        catch { failed = "この環境では WebGL が使えないので、3D を描けない（図・説明のタブと結果のグラフは使える）"; return; }
        host.append(canvas);
        const scene = new T.Scene();
        scene.add(new T.AmbientLight(0xffffff, 1.2));
        const sun = new T.DirectionalLight(0xffffff, 2.2);
        sun.position.set(2, 4, 3);
        scene.add(sun);
        const camera = new T.PerspectiveCamera(40, 1, 0.01, 1e4);
        camera.up.set(0, 1, 0); // Modelica の World の重力は既定で -y（MultiBody の既定の向き）
        const controls = new OrbitControls(camera, canvas);
        controls.listenToKeyEvents(canvas);
        canvas.tabIndex = 0;
        canvas.setAttribute("aria-label", "3D の表示（ドラッグで回転、ホイールで拡大、矢印キーで移動）");

        // 形は単位の大きさで 1 つずつ共有し、Shape ごとの大きさは行列で掛ける。長さの向きが x、始点が原点
        const geo: Record<Kind, any> = {
          box: new T.BoxGeometry(1, 1, 1).translate(0.5, 0, 0),
          cylinder: new T.CylinderGeometry(0.5, 0.5, 1, 24).rotateZ(-Math.PI / 2).translate(0.5, 0, 0),
          cone: new T.ConeGeometry(0.5, 1, 24).rotateZ(-Math.PI / 2).translate(0.5, 0, 0),
          sphere: new T.SphereGeometry(0.5, 24, 16).translate(0.5, 0, 0),
        };
        const meshes = shapes.bodies.map((b) => {
          const kind = kindOf(b.shapeType);
          const m = new T.Mesh(geo[kind], new T.MeshLambertMaterial({ color: 0x0080ff }));
          m.matrixAutoUpdate = false;
          m.userData.sphere = kind === "sphere";
          scene.add(m);
          return m;
        });

        const rows = data[0]?.length ?? 0;
        const bb = bounds(shapes.bodies, rows, colAt);
        const center = bb?.center ?? [0, 0, 0];
        const radius = bb?.radius ?? 1;
        let grid: any;
        restyle = () => {
          if (grid) { scene.remove(grid); grid.geometry.dispose(); grid.material.dispose(); }
          const c = new T.Color(cssVar("--border") || "#888");
          grid = new T.GridHelper(radius * 4, 16, c, c);
          grid.position.set(center[0], (bb?.minY ?? 0) - radius * 0.05, center[2]);
          scene.add(grid);
          draw?.();
        };
        const resize = () => {
          const w = host.clientWidth || 300, h = host.clientHeight || 200;
          renderer.setSize(w, h, false);
          camera.aspect = w / h;
          camera.updateProjectionMatrix();
          draw?.();
        };
        draw = () => {
          const col = colAt(row);
          const at: string[] = [];
          shapes.bodies.forEach((b, i) => {
            const p = bodyPose(b, col);
            const m = meshes[i];
            m.visible = !!p;
            at.push(p ? p.pos.map((x) => x.toFixed(4)).join(",") : "");
            if (!p) return;
            m.matrix.set(...poseMatrix(p, m.userData.sphere));
            m.material.color.setRGB(p.color[0] / 255, p.color[1] / 255, p.color[2] / 255);
          });
          pos = at.join(";");
          renderer.render(scene, camera);
        };
        const dist = (radius * 1.3) / Math.tan((camera.fov * Math.PI) / 360);
        camera.position.set(center[0] + dist * 0.5, center[1] + dist * 0.35, center[2] + dist * 0.8);
        controls.target.set(center[0], center[1], center[2]);
        controls.update();
        controls.addEventListener("change", () => draw?.());
        const ro = new ResizeObserver(resize);
        ro.observe(host);
        restyle();
        resize();
        ready = true;
        dispose = () => {
          ro.disconnect();
          controls.dispose();
          meshes.forEach((m) => m.material.dispose());
          Object.values(geo).forEach((g) => g.dispose());
          if (grid) { grid.geometry.dispose(); grid.material.dispose(); }
          renderer.dispose();
          renderer.forceContextLoss();
          canvas.remove();
        };
      } catch (e) {
        failed = `3D の描画を始められなかった: ${e instanceof Error ? e.message : String(e)}`;
      }
    })();
    return () => { gone = true; draw = restyle = undefined; dispose(); };
  });
</script>

<div class="v3" data-anim3d data-ready={ready} data-shapes={shapes.bodies.length} data-pos={pos} data-row={row}>
  {#if failed}<p class="fail" role="status" data-anim3d-fail>{failed}</p>{/if}
  <div class="host" bind:this={host} hidden={!!failed}></div>
  <p class="note">
    {shapes.bodies.length} 個の形{shapes.skipped ? `（上限を超えた ${shapes.skipped} 個は描かない）` : ""}{sub ? `。箱で代用: ${sub}` : ""}
  </p>
</div>

<style>
  .v3 { flex: 1; min-height: 0; display: flex; flex-direction: column; }
  .host { flex: 1; min-height: 12rem; position: relative; }
  .host :global(canvas) { width: 100%; height: 100%; display: block; touch-action: none; }
  .host :global(canvas:focus-visible) { outline: 2px solid var(--accent); }
  .note, .fail { margin: .25rem 0; color: var(--muted); font-size: .85em; }
  .fail { color: var(--warn); }
</style>
