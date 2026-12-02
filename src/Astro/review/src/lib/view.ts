import type { Manifest, Variant } from './manifest.ts';
import { isScored, total, type Scores } from './scoring.ts';

export type Filter = { layout: string; style: string; tool: string; scored: 'all' | 'yes' | 'no'; sort: 'id' | 'total' };
export const NO_FILTER: Filter = { layout: '', style: '', tool: '', scored: 'all', sort: 'id' };

// 絞り込みと、合計点の降順（未採点は最後）への並べ替え
export function filterVariants(m: Manifest, scores: Scores, f: Filter): Variant[] {
  const out = m.variants.filter(
    (v) =>
      (!f.layout || v.layout === f.layout) &&
      (!f.style || v.style === f.style) &&
      (!f.tool || v.tools.includes(f.tool)) &&
      (f.scored === 'all' || isScored(scores[v.id]) === (f.scored === 'yes')),
  );
  if (f.sort === 'total') out.sort((a, b) => (total(scores[b.id], m) ?? -1) - (total(scores[a.id], m) ?? -1));
  return out;
}

export type Ranked = { variant: Variant; total: number; mean: number };

// 順位の表（採点済みだけ。合計の降順、同点は id 順）
export function ranking(m: Manifest, scores: Scores): Ranked[] {
  return m.variants
    .flatMap((variant) => {
      const t = total(scores[variant.id], m);
      return t === null ? [] : [{ variant, total: t, mean: t / Object.keys(scores[variant.id].scores).length }];
    })
    .sort((a, b) => b.mean - a.mean || b.total - a.total || a.variant.id.localeCompare(b.variant.id));
}

// 軸ごとの平均（その軸を採点した案だけで割る）。誰も付けていなければ null
export function axisMeans(m: Manifest, scores: Scores): { axis: string; mean: number | null; n: number }[] {
  return m.axes.map((a) => {
    const vals = Object.values(scores).map((e) => e.scores[a.id]).filter((s) => s !== undefined);
    return { axis: a.id, n: vals.length, mean: vals.length ? vals.reduce((x, y) => x + y, 0) / vals.length : null };
  });
}
