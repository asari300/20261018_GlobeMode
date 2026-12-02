// 島から切り離した純粋な関数の試験（Node 24 は .ts をそのまま読む）。fixture は tests/fixtures の見本 6 案
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { validateManifest } from '../src/lib/manifest.ts';
import { fromJson, fromMarkdown, toJson, toMarkdown, total } from '../src/lib/scoring.ts';
import { axisMeans, filterVariants, NO_FILTER, ranking } from '../src/lib/view.ts';
import { APPS, isLocal } from '../src/lib/apps.ts';

const raw = JSON.parse(readFileSync(new URL('../tests/fixtures/manifest.json', import.meta.url), 'utf8'));
const m = validateManifest(raw);
const scores = {
  V001: { scores: { A1: 5, A2: 4, A3: 3, A4: 5 }, memo: '良い' },
  V002: { scores: { A1: 2, A3: 1 }, memo: 'a | b\\c\n二行目' },
  V004: { scores: {}, memo: 'メモだけ' },
};

test('scoring.md は 書く → 読む → 書く で同じ', () => {
  const md = toMarkdown(scores, m);
  assert.match(md, /^\| id \| 配置 \| スタイル \| 見やすさ \| 操作の速さ \| 密度 \| 好み \| 合計 \| メモ \|$/m);
  assert.match(md, /^\| V001 \| L01 左にツリー \| S01 フラット \| 5 \| 4 \| 3 \| 5 \| 17 \| 良い \|$/m);
  const { scores: back, warnings } = fromMarkdown(md, m);
  assert.deepEqual(warnings, []);
  assert.deepEqual(back, scores);
  assert.equal(toMarkdown(back, m), md);
  assert.equal(md.trim().split('\n').length, 2 + m.variants.length); // 見出し + 区切り + 1 案 1 行
});

test('合計は付けた軸だけの和、未採点は null', () => {
  assert.equal(total(scores.V001, m), 17);
  assert.equal(total(scores.V002, m), 3);
  assert.equal(total(scores.V003, m), null);
});

test('読めない行は warnings に出し、範囲外の点は取らない', () => {
  const md = '前置き\n\n| id | 配置 | スタイル | 見やすさ | 謎の軸 | 合計 | メモ |\n| --- | --- | --- | --- | --- | --- | --- |\n| V001 | x | y | 9 | 3 | 3 | |\n| V999 | x | y | 1 | 1 | 2 | |\n';
  const { scores: s, warnings } = fromMarkdown(md, m);
  assert.deepEqual(s, {});
  assert.equal(warnings.length, 3);
});

test('JSON も往復する。壊れた JSON は例外', () => {
  assert.deepEqual(fromJson(toJson(scores)), scores);
  assert.throws(() => fromJson('[1]'));
  assert.throws(() => fromJson('{'));
});

test('manifest の誤りを全部まとめて出す', () => {
  const bad = structuredClone(raw);
  bad.variants[0].layout = 'LXX';
  bad.variants[1].id = bad.variants[2].id;
  bad.variants[3].file = '../x.html';
  delete bad.axes[0].criteria;
  assert.throws(() => validateManifest(bad), (e) => {
    for (const s of ['axes[0].criteria', 'variants[0].layout: LXX', 'variants[2].id: V003 が重複', 'variants[3].file']) assert.ok(e.message.includes(s), s + '\n' + e.message);
    return true;
  });
  assert.throws(() => validateManifest([]), /最上位/);
  assert.throws(() => validateManifest({}), /manifest.axes/);
});

test('絞り込み・並べ替え・順位・軸ごとの平均', () => {
  assert.equal(filterVariants(m, scores, { ...NO_FILTER, layout: 'L01' }).length, 2);
  assert.deepEqual(filterVariants(m, scores, { ...NO_FILTER, scored: 'yes' }).map((v) => v.id), ['V001', 'V002']);
  assert.deepEqual(filterVariants(m, scores, { ...NO_FILTER, sort: 'total' }).map((v) => v.id).slice(0, 2), ['V001', 'V002']);
  assert.deepEqual(ranking(m, scores).map((r) => r.variant.id), ['V001', 'V002']);
  assert.deepEqual(axisMeans(m, scores).map((x) => [x.axis, x.n, x.mean]), [['A1', 2, 3.5], ['A2', 1, 4], ['A3', 2, 2], ['A4', 1, 5]]);
});

test('各アプリの URL は localhost だけ', () => {
  assert.ok(APPS.length >= 13);
  for (const a of APPS) assert.ok(isLocal(a.url), a.url);
  assert.equal(isLocal('https://example.com/'), false);
});

// S387 の本物の案と採点表があれば、manifest が通り、空の scoring.md が警告なしで読め、書き戻した見出しと V001 の行が scoring.md と同じ
test('doc/design の manifest と scoring.md（あれば）', { skip: !existsSync(new URL('../../../../doc/design/variants/manifest.json', import.meta.url)) }, () => {
  const real = validateManifest(JSON.parse(readFileSync(new URL('../../../../doc/design/variants/manifest.json', import.meta.url), 'utf8')));
  const md = readFileSync(new URL('../../../../doc/design/scoring.md', import.meta.url), 'utf8');
  assert.deepEqual(fromMarkdown(md, real).warnings, []);
  const out = toMarkdown({}, real).split('\n');
  assert.ok(md.includes(out[0]), '見出し行が scoring.md と違う');
  assert.ok(md.includes(out[2]), 'V001 の行が scoring.md と違う');
});

// #184: manifest に無い軸（名前を変えた・減らした）は、平均の割る数に入れない
test('順位の平均は manifest の軸だけで割る', () => {
  const r = ranking(m, { V001: { scores: { old: 5, A1: 4 }, memo: '' } });
  assert.deepEqual(r.map((x) => [x.total, x.mean]), [[4, 4]]);
});

// #184: メモに文字どおりの <br> があっても、Markdown の往復で改行にならない
test('メモの <br> と \\ は Markdown の往復で保たれる', () => {
  const memo = 'use <br> tag\\<br>と\\\\\n次の行 | 終わり<br>';
  const s = { V001: { scores: { A1: 3 }, memo } };
  assert.deepEqual(fromMarkdown(toMarkdown(s, m), m).scores, s);
});
