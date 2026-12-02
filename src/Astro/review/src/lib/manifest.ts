// S387 と決めた manifest.json の形と検証。Node（ビルド）とブラウザ（島）の両方から読むので、node:fs は使わない
export type Axis = { id: string; name: string; criteria: string };
export type Layout = { id: string; name: string; note: string };
export type Style = { id: string; name: string };
export type Variant = { id: string; layout: string; style: string; file: string; title: string; tools: string[] };
export type Manifest = { axes: Axis[]; layouts: Layout[]; styles: Style[]; variants: Variant[] };

// S387 の title は「V001 …」と id から始まる。重ねて出さない
export const label = (v: Pick<Variant, 'id' | 'title'>) => (v.title.startsWith(v.id) ? v.title : `${v.id} ${v.title}`);

const isObj = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null && !Array.isArray(v);
const isStr = (v: unknown): v is string => typeof v === 'string' && v.length > 0;

// 誤りを全部集めて 1 つの Error にする（どこが壊れているかを一度で分かるように）
export function validateManifest(raw: unknown): Manifest {
  const errors: string[] = [];
  if (!isObj(raw)) throw new Error('manifest: 最上位がオブジェクトでない');
  const list = (key: string): Record<string, unknown>[] => {
    const v = raw[key];
    if (!Array.isArray(v) || v.length === 0) {
      errors.push(`manifest.${key}: 空でない配列が要る`);
      return [];
    }
    return v.filter((x, i) => isObj(x) || (errors.push(`manifest.${key}[${i}]: オブジェクトでない`), false)) as Record<string, unknown>[];
  };
  const seen = (key: string, items: Record<string, unknown>[], fields: string[]) => {
    const ids = new Set<string>();
    items.forEach((it, i) => {
      for (const f of fields) if (!isStr(it[f])) errors.push(`manifest.${key}[${i}].${f}: 文字列が要る`);
      if (isStr(it.id)) {
        if (ids.has(it.id)) errors.push(`manifest.${key}[${i}].id: ${it.id} が重複`);
        ids.add(it.id);
      }
    });
    return ids;
  };
  const axes = list('axes'), layouts = list('layouts'), styles = list('styles'), variants = list('variants');
  seen('axes', axes, ['id', 'name', 'criteria']);
  const layoutIds = seen('layouts', layouts, ['id', 'name']);
  const styleIds = seen('styles', styles, ['id', 'name']);
  seen('variants', variants, ['id', 'layout', 'style', 'file', 'title']);
  variants.forEach((v, i) => {
    if (isStr(v.layout) && !layoutIds.has(v.layout)) errors.push(`manifest.variants[${i}].layout: ${v.layout} は layouts に無い`);
    if (isStr(v.style) && !styleIds.has(v.style)) errors.push(`manifest.variants[${i}].style: ${v.style} は styles に無い`);
    if (isStr(v.file) && (v.file.startsWith('/') || v.file.split('/').includes('..') || !v.file.endsWith('.html')))
      errors.push(`manifest.variants[${i}].file: ${v.file} は manifest からの相対の .html でなければならない`);
    if (v.tools !== undefined && !(Array.isArray(v.tools) && v.tools.every((t) => typeof t === 'string')))
      errors.push(`manifest.variants[${i}].tools: 文字列の配列が要る`);
  });
  if (errors.length) throw new Error(errors.join('\n'));
  const m = raw as unknown as Manifest;
  m.layouts.forEach((l) => (l.note ??= ''));
  m.variants.forEach((v) => (v.tools ??= []));
  return m;
}
