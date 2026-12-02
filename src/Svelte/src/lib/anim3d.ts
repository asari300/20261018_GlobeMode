// S395: MultiBody の Shape の姿勢（結果の列から引く）。Shape の抽出・`shapeType` の解決は Rust（`Backend.anim3d`）で、
// ここは Rust の `globe_mode_sim::anim3d::pose` と同じ式を、結果の列の値で計算するだけ（全時刻 × 全 Shape の姿勢を運ばないため。ADR-0043）。
// 式を変えるときは Rust の `pose` と tests/test_anim3d.mjs を同時に直す。

import type { Anim3dBody } from "./backend";

type V3 = [number, number, number];
export interface Pose { pos: V3; axes: [V3, V3, V3]; size: V3; color: V3 }
/** 結果の列の番号 → ある時刻の値（`columns.data[i][row]`） */
export type Col = (i: number) => number;

const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
function unit(v: V3): V3 | null {
  const n = Math.hypot(v[0], v[1], v[2]);
  return n > 1e-12 && Number.isFinite(n) ? [v[0] / n, v[1] / n, v[2] / n] : null;
}

/** 長さの向きを x、幅の向きを直交化して y、z = x × y（MSL の `Shape` と同じ）。位置は `r + Tᵀ r_shape`。有限でない値があれば null */
export function bodyPose(b: Anim3dBody, v: Col): Pose | null {
  const v3 = (c: number[]) => c.map(v) as V3;
  const t = b.t.map(v3);
  const world = (x: V3): V3 => [0, 1, 2].map((j) => t[0][j] * x[0] + t[1][j] * x[1] + t[2][j] * x[2]) as V3;
  const ex = unit(v3(b.lengthDirection)) ?? [1, 0, 0];
  const ez = unit(cross(ex, v3(b.widthDirection))) ?? unit(cross(ex, [0, 1, 0])) ?? unit(cross(ex, [0, 0, 1])) ?? [0, 0, 1];
  const ey = cross(ez, ex);
  const r = v3(b.r);
  const rs = world(v3(b.rShape));
  const p: Pose = { pos: [r[0] + rs[0], r[1] + rs[1], r[2] + rs[2]], axes: [world(ex), world(ey), world(ez)], size: v3(b.size), color: v3(b.color) };
  return [...p.pos, ...p.axes.flat(), ...p.size].every(Number.isFinite) ? p : null;
}

/** three.js の Matrix4.set に渡す行優先の 16 値。列は x・y・z の軸に (長さ, 幅, 高さ) を掛けたもの。球は 3 辺とも長さ（直径） */
export function poseMatrix(p: Pose, sphere = false): number[] {
  const [l, w, h] = sphere ? [p.size[0], p.size[0], p.size[0]] : p.size;
  const [x, y, z] = p.axes;
  return [x[0] * l, y[0] * w, z[0] * h, p.pos[0], x[1] * l, y[1] * w, z[1] * h, p.pos[1], x[2] * l, y[2] * w, z[2] * h, p.pos[2], 0, 0, 0, 1];
}

/** 描く形。box・cylinder・cone・sphere のほかは箱で代用する（pipe・beam・gearwheel・spring・外部の形状ファイルなど） */
export const KINDS = ["box", "cylinder", "cone", "sphere"] as const;
export type Kind = (typeof KINDS)[number];
export const kindOf = (shapeType: string): Kind => ((KINDS as readonly string[]).includes(shapeType) ? (shapeType as Kind) : "box");

/** 箱で代用した形の種類ごとの数（引けなかった shapeType は "?"）。表示用 */
export function substituted(bodies: Anim3dBody[]): Record<string, number> {
  const out: Record<string, number> = {};
  for (const b of bodies) if (kindOf(b.shapeType) !== b.shapeType) out[b.shapeType || "?"] = (out[b.shapeType || "?"] ?? 0) + 1;
  return out;
}

/** 全部の Shape の位置の外接球（サンプルした行で）。カメラの初期位置とグリッドの高さに使う。位置が 1 つも有限でなければ null */
export function bounds(bodies: Anim3dBody[], rowCount: number, at: (row: number) => Col): { center: V3; radius: number; minY: number } | null {
  const lo: V3 = [Infinity, Infinity, Infinity];
  const hi: V3 = [-Infinity, -Infinity, -Infinity];
  const step = Math.max(1, Math.floor(rowCount / 100));
  const rows = Array.from({ length: Math.ceil(rowCount / step) }, (_, k) => k * step).concat(rowCount - 1);
  for (const row of rows) {
    const col = at(row);
    for (const b of bodies) {
      const p = bodyPose(b, col);
      if (!p) continue;
      const reach = Math.max(...p.size.map(Math.abs)); // 形の広がり（長さ・幅・高さの大きいもの）
      for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], p.pos[k] - reach); hi[k] = Math.max(hi[k], p.pos[k] + reach); }
    }
  }
  if (!lo.every(Number.isFinite)) return null;
  const center = lo.map((l, k) => (l + hi[k]) / 2) as V3;
  return { center, radius: Math.max(1e-3, Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / 2), minY: lo[1] };
}
