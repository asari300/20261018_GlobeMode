// 採点の純粋な関数。doc/design/scoring.md の表 `| id | 配置 | スタイル | <軸の name…> | 合計 | メモ |`（1 行 1 案）の読み書きと JSON
import type { Manifest } from './manifest.ts';

export type Entry = { scores: Record<string, number>; memo: string }; // scores のキーは軸の id、点は 1〜5
export type Scores = Record<string, Entry>; // キーは案の id

export const MAX_SCORE = 5;

export function total(entry: Entry | undefined, m: Pick<Manifest, 'axes'>): number | null {
  const vals = m.axes.map((a) => entry?.scores[a.id]).filter((s): s is number => s !== undefined);
  return vals.length ? vals.reduce((a, b) => a + b, 0) : null;
}

/** 点を付けた軸の数（manifest に無い軸は数えない。total と同じ範囲） */
export const scoredAxes = (entry: Entry | undefined, m: Pick<Manifest, 'axes'>) => m.axes.filter((a) => entry?.scores[a.id] !== undefined).length;

export const isScored = (entry: Entry | undefined) => !!entry && Object.keys(entry.scores).length > 0;

// 改行は `<br>`。メモに元からある `<br>` は `\<br>` に逃がし、往復で改行にしない（#184）。unesc は 1 回の走査で `\x` と `<br>` を戻す
const esc = (s: string) => s.replace(/\\/g, '\\\\').replace(/\|/g, '\\|').replace(/<br>/g, '\\<br>').replace(/\r?\n/g, '<br>');
const unesc = (s: string) => s.replace(/\\([\\|<])|<br>/g, (_, c: string | undefined) => c ?? '\n');

// `\|` を区切りと取り違えない分割（行は ` |` で終わるので、最後の | だけ落とす）
function cells(line: string): string[] {
  const body = line.trim().replace(/^\|/, '').replace(/\|$/, '');
  const out: string[] = [];
  let cur = '';
  for (let i = 0; i < body.length; i++) {
    if (body[i] === '\\' && i + 1 < body.length) cur += body[i] + body[++i];
    else if (body[i] === '|') (out.push(cur.trim()), (cur = ''));
    else cur += body[i];
  }
  out.push(cur.trim());
  return out;
}

export function toMarkdown(scores: Scores, m: Manifest): string {
  const lname = new Map(m.layouts.map((l) => [l.id, l.name]));
  const sname = new Map(m.styles.map((s) => [s.id, s.name]));
  const head = ['id', '配置', 'スタイル', ...m.axes.map((a) => a.name), '合計', 'メモ'];
  const lines = [`| ${head.join(' | ')} |`, `| ${head.map(() => '---').join(' | ')} |`];
  for (const v of m.variants) {
    const e = scores[v.id];
    const t = total(e, m);
    const row = [v.id, esc(`${v.layout} ${lname.get(v.layout) ?? ''}`.trim()), esc(`${v.style} ${sname.get(v.style) ?? ''}`.trim()), // S387 の scoring.md と同じ「L01 Rumoca 型」
      ...m.axes.map((a) => String(e?.scores[a.id] ?? '')), t === null ? '' : String(t), esc(e?.memo ?? '')];
    lines.push(`| ${row.join(' | ')} |`);
  }
  return lines.join('\n') + '\n';
}

// 表の外の文章は読み飛ばす。読めなかった行・軸は warnings に出す
export function fromMarkdown(text: string, m: Manifest): { scores: Scores; warnings: string[] } {
  const scores: Scores = {};
  const warnings: string[] = [];
  const ids = new Set(m.variants.map((v) => v.id));
  let cols: (string | null)[] | null = null; // 列ごとの軸 id（軸でない列は null）
  let memoCol = -1;
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim().startsWith('|')) continue;
    const c = cells(line);
    if (c.every((x) => /^:?-{3,}:?$/.test(x))) continue;
    if (c[0] === 'id') {
      cols = c.map((name) => m.axes.find((a) => a.name === name)?.id ?? null);
      memoCol = c.indexOf('メモ');
      c.forEach((name, i) => {
        if (i >= 3 && cols![i] === null && name !== '合計' && name !== 'メモ') warnings.push(`軸「${name}」は manifest に無いので読み飛ばした`);
      });
      continue;
    }
    if (!cols) continue;
    if (!ids.has(c[0])) { warnings.push(`案 ${c[0]} は manifest に無いので読み飛ばした`); continue; }
    const entry: Entry = { scores: {}, memo: memoCol >= 0 ? unesc(c[memoCol] ?? '') : '' };
    cols.forEach((axis, i) => {
      if (!axis || !c[i]) return;
      const n = Number(c[i]);
      if (Number.isInteger(n) && n >= 1 && n <= MAX_SCORE) entry.scores[axis] = n;
      else warnings.push(`${c[0]} の「${m.axes.find((a) => a.id === axis)!.name}」の値 ${c[i]} は 1〜${MAX_SCORE} でないので読み飛ばした`);
    });
    if (isScored(entry) || entry.memo) scores[c[0]] = entry;
  }
  return { scores, warnings };
}

export const toJson = (scores: Scores) => JSON.stringify(scores, null, 2) + '\n';

export function fromJson(text: string): Scores {
  const raw = JSON.parse(text);
  if (typeof raw !== 'object' || raw === null || Array.isArray(raw)) throw new Error('採点の JSON はオブジェクトでなければならない');
  const out: Scores = {};
  for (const [id, e] of Object.entries(raw as Record<string, any>)) {
    const s: Record<string, number> = {};
    for (const [k, v] of Object.entries(e?.scores ?? {})) if (Number.isInteger(v) && (v as number) >= 1 && (v as number) <= MAX_SCORE) s[k] = v as number;
    out[id] = { scores: s, memo: typeof e?.memo === 'string' ? e.memo : '' };
  }
  return out;
}
