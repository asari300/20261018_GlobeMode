// S386: DynamicSelect の動的な式（Rust の globe-mode-fmt が式の木にしたもの。ADR-0043）を、実行の結果のある時刻の値で評価して図形を描き直す。
// 解析は Rust。ここは木をたどって四則・比較・if・min/max・String(…) を計算するだけ。変数が結果に無い・型が合わないときは静的な値のまま。

import type { Diagram, Icon, IconShape } from "./backend";

/** 式の木（globe-mode-lsp の icon.rs の `expr`）。数・真偽はそのまま、ほかは先頭が種類の配列 */
export type DynExpr = number | boolean | [string, ...unknown[]];
type V = number | boolean | string | V[];
/** 結果の列の名前から、選んだ時刻の値を引く。無ければ undefined */
export type Lookup = (name: string) => number | undefined;

class Miss extends Error {}
const miss = (): never => { throw new Miss(); };
const n = (v: V): number => (typeof v === "number" ? v : typeof v === "boolean" ? Number(v) : miss());
const b = (v: V): boolean => (typeof v === "boolean" ? v : typeof v === "number" ? v !== 0 : miss()); // 結果の Boolean は 0 / 1

const MATH: Record<string, (x: number) => number> = { abs: Math.abs, sign: Math.sign, sqrt: Math.sqrt, floor: Math.floor, ceil: Math.ceil, integer: Math.floor, sin: Math.sin, cos: Math.cos, tan: Math.tan, exp: Math.exp, log: Math.log };

/** Modelica の `String(x, significantDigits = d, minimumLength = m, leftJustified = l)`（d の既定 6。%g と同じく末尾の 0 を落とす。d = 0 は整数） */
export function modelicaString(x: number, named: Record<string, V> = {}): string {
  // toFixed・toExponential は 0〜100 桁までなので桁数を丸める（S392）
  const d = named.significantDigits === undefined ? 6 : Math.min(n(named.significantDigits), 90);
  let s: string;
  if (d <= 0 || Number.isInteger(x) && Math.abs(x) < 1e15) s = String(Math.round(x));
  else {
    const e = x === 0 ? 0 : Math.floor(Math.log10(Math.abs(x)));
    s = e < -4 || e >= d ? x.toExponential(Math.max(0, d - 1)).replace(/\.?0+e/, "e") : x.toFixed(Math.max(0, d - 1 - e)).replace(/(\.\d*?)0+$/, "$1").replace(/\.$/, "");
  }
  const m = named.minimumLength === undefined ? 0 : Math.min(n(named.minimumLength), 200); // padEnd に 1e9 を渡さない
  return named.leftJustified === false ? s.padStart(m) : s.padEnd(m);
}

function ev(e: unknown, get: Lookup): V {
  if (typeof e === "number" || typeof e === "boolean") return e;
  if (!Array.isArray(e)) return miss();
  const [head, ...a] = e as [string, ...unknown[]];
  const arg = (i: number) => ev(a[i], get);
  switch (head) {
    case "var": { const v = a[0] === "time" ? get("time") : get(a[0] as string); return v === undefined || !Number.isFinite(v) ? miss() : v; }
    case "str": return a[0] as string;
    case "array": return a.map((x) => ev(x, get));
    case "neg": return -n(arg(0));
    case "not": return !b(arg(0));
    case "+": { const [x, y] = [arg(0), arg(1)]; return typeof x === "string" && typeof y === "string" ? x + y : n(x) + n(y); }
    case "-": return n(arg(0)) - n(arg(1));
    case "*": return n(arg(0)) * n(arg(1));
    case "/": return n(arg(0)) / n(arg(1));
    case "^": return n(arg(0)) ** n(arg(1));
    case "<": return n(arg(0)) < n(arg(1));
    case "<=": return n(arg(0)) <= n(arg(1));
    case ">": return n(arg(0)) > n(arg(1));
    case ">=": return n(arg(0)) >= n(arg(1));
    case "==": return n(arg(0)) === n(arg(1));
    case "<>": return n(arg(0)) !== n(arg(1));
    case "and": return b(arg(0)) && b(arg(1));
    case "or": return b(arg(0)) || b(arg(1));
    case "if": {
      for (let i = 0; i + 1 < a.length; i += 2) if (b(arg(i))) return arg(i + 1);
      return arg(a.length - 1);
    }
    case "call": {
      const [f, pos, named] = a as [string, unknown[], Record<string, unknown>];
      const p = pos.map((x) => ev(x, get));
      if (f === "noEvent" || f === "smooth") return p[p.length - 1] ?? miss();
      if (f === "min" || f === "max") return p.length === 2 ? Math[f](n(p[0]), n(p[1])) : miss();
      if (f === "String") {
        const nm = Object.fromEntries(Object.entries(named).map(([k, v]) => [k, ev(v, get)]));
        return typeof p[0] === "boolean" ? String(p[0]) : modelicaString(n(p[0] ?? miss()), nm);
      }
      return MATH[f] ? MATH[f](n(p[0] ?? miss())) : miss();
    }
  }
  return miss();
}

/** 式を評価する。結果に無い変数・型の合わない値・評価の例外（深すぎる木の RangeError など）は undefined（静的な値のまま。S392） */
export function evaluate(e: DynExpr, get: Lookup): V | undefined {
  try {
    return ev(e, get);
  } catch {
    return undefined;
  }
}

const isNum = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const pair = (v: V | undefined): [number, number] | null => (Array.isArray(v) && v.length === 2 && v.every(isNum) ? [v[0] as number, v[1] as number] : null);
const color = (v: V | undefined): [number, number, number] | null => (Array.isArray(v) && v.length === 3 && v.every(isNum) ? (v.map((c) => Math.max(0, Math.min(255, Math.round(c as number)))) as [number, number, number]) : null);

/**
 * 図形 1 つを結果の値で描き直す。見えなければ null。動的な式の無い図形は同じものを返す。
 * `get` を省くと静的な表示（`hidden` の図形は描かない）。
 */
export function animateShape(s: IconShape, get?: Lookup): IconShape | null {
  const d = s.dynamic;
  if (!get || !d || !Object.keys(d).length) return s.hidden ? null : s;
  const at = (k: keyof NonNullable<IconShape["dynamic"]>) => (d[k] === undefined ? undefined : evaluate(d[k]!, get));
  const vis = at("visible");
  if (typeof vis === "boolean" || typeof vis === "number" ? !b(vis) : s.hidden) return null;
  const out = { ...s, hidden: false }; // 描く側（shape-svg）は hidden を描かない
  const ext = at("extent");
  if (Array.isArray(ext) && ext.length === 2) { const [p, q] = [pair(ext[0]), pair(ext[1])]; if (p && q) out.extent = [p[0], p[1], q[0], q[1]]; }
  const pts = at("points");
  if (Array.isArray(pts) && pts.length >= 2) { const ps = pts.map(pair); if (ps.every((p) => p)) out.points = ps as [number, number][]; }
  const o = pair(at("origin"));
  if (o) out.origin = o;
  const r = at("rotation");
  if (isNum(r)) out.rotation = r;
  const f = color(at("fill"));
  if (f && s.fill) out.fill = f; // 塗りの無い図形（fillPattern = None）は塗らない
  const l = color(at("line"));
  if (l && s.line) out.line = l;
  const t = at("text");
  if (typeof t === "string") out.text = t;
  return out;
}

const shapesOf = (list: IconShape[], get?: Lookup) => list.map((s) => animateShape(s, get)).filter((s): s is IconShape => s !== null);

/** アイコン（自分のクラスの変数をそのまま引く） */
export const animateIcon = (icon: Icon, get?: Lookup): Icon => ({ ...icon, shapes: shapesOf(icon.shapes, get) });

/** 図。部品の中の図形は変数名に部品の名前を前置して引く（`tank.level`） */
export const animateDiagram = (d: Diagram, get?: Lookup): Diagram => ({
  ...d,
  shapes: shapesOf(d.shapes, get),
  parts: d.parts.map((p) => ({ ...p, shapes: shapesOf(p.shapes, get && ((name) => (name === "time" ? get(name) : get(`${p.name}.${name}`)))) })),
});

/** 図形に動的な式が 1 つでもあるか（アニメーションの操作を出すか） */
export const hasDynamic = (shapes: IconShape[]) => shapes.some((s) => s.dynamic && Object.keys(s.dynamic).length > 0);

/** 結果の列（Columns。names は time を除く、data の 1 本目が time）から、行を選ぶと Lookup を返す関数を作る（名前の索引は 1 回だけ作る） */
export function lookupRows(names: string[], data: ArrayLike<number | null>[]): (row: number) => Lookup {
  const index = new Map(names.map((name, i) => [name, i + 1]));
  return (row) => (name) => {
    const i = name === "time" ? 0 : index.get(name);
    const v = i === undefined ? undefined : data[i]?.[row];
    return v === null || v === undefined ? undefined : v;
  };
}

/** 時刻 t 以下で最後の行（結果の時刻は昇順）。範囲の外は端 */
export function rowAt(time: ArrayLike<number | null>, t: number): number {
  let [lo, hi] = [0, time.length - 1];
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if ((time[mid] ?? -Infinity) <= t) lo = mid;
    else hi = mid - 1;
  }
  return Math.max(0, lo);
}
