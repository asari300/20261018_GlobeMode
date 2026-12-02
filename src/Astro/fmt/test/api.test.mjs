// 実行には GLOBE_BIN（globe CLI の場所）が要る。例: GLOBE_BIN=…/target/debug/globe pnpm test
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chmodSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { MAX_BODY, UsageError, format, intIn, lint, readBody } from '../src/lib/globe.ts';

const sample = readFileSync(
  fileURLToPath(new URL('../../../Rust/mod/globe-mode-fmt/tests/data/objects_before.mo', import.meta.url)),
  'utf8',
);

test('format が例題に origin を足す', async () => {
  const r = await format(sample);
  assert.equal(r.ok, true, r.error ?? '');
  assert.ok(r.text.includes('origin = {0, 0}'), 'origin = {0, 0} が無い');
});

test('format は文法が壊れた入力を ok:false で返す', async () => {
  const r = await format('model A\n');
  assert.equal(r.ok, false);
  assert.equal(r.text, null);
  assert.equal(typeof r.error, 'string');
});

test('lint は messages の配列を返す', async () => {
  const r = await lint(sample);
  assert.ok(Array.isArray(r.messages));
  for (const m of r.messages) {
    assert.deepEqual(Object.keys(m).sort(), ['column', 'line', 'message', 'rule']);
  }
});

test('lint は知らない規則名を UsageError で断る（API は 400。#172）', async () => {
  await assert.rejects(lint(sample, ['no-such-rule']), UsageError);
});

test('readBody は 1 MiB を超える本文を null にする', async () => {
  const post = (body) => new Request('http://x/api/format', { method: 'POST', body });
  assert.equal(await readBody(post('a'.repeat(MAX_BODY))), 'a'.repeat(MAX_BODY));
  assert.equal(await readBody(post('a'.repeat(MAX_BODY + 1))), null);
});

test('intIn は整数で範囲に収まるものだけを通す（width は 1〜1000、S383）', () => {
  for (const w of [1, 80, 1000]) assert.equal(intIn(w, 1, 1000), true, String(w));
  for (const w of [0, 1001, 1e21, 1.5, NaN, '80', null]) assert.equal(intIn(w, 1, 1000), false, String(w));
  assert.equal(intIn(0, 0, 16), true);
  assert.equal(intIn(17, 0, 16), false);
});

test('遅い globe は時間切れで投げる', async () => {
  const slow = join(mkdtempSync(join(tmpdir(), 'globe-slow-')), 'slow.sh');
  writeFileSync(slow, '#!/bin/sh\nexec sleep 30\n');
  chmodSync(slow, 0o755);
  const saved = { bin: process.env.GLOBE_BIN, timeout: process.env.GLOBE_TIMEOUT_MS };
  process.env.GLOBE_BIN = slow;
  process.env.GLOBE_TIMEOUT_MS = '200';
  try {
    await assert.rejects(format('model A end A;'), /時間内/);
  } finally {
    process.env.GLOBE_BIN = saved.bin;
    if (saved.timeout === undefined) delete process.env.GLOBE_TIMEOUT_MS;
    else process.env.GLOBE_TIMEOUT_MS = saved.timeout;
  }
});

// #78: globe を待つ間もイベントループは止まらない（spawnSync だと 1 要求が全部の要求を待たせた）
test('遅い globe を待つ間も、イベントループが動く', async () => {
  const slow = join(mkdtempSync(join(tmpdir(), 'globe-slow-')), 'slow.sh');
  writeFileSync(slow, '#!/bin/sh\nsleep 0.6\necho \'{"ok":true,"text":"x","error":null}\'\n');
  chmodSync(slow, 0o755);
  const saved = process.env.GLOBE_BIN;
  process.env.GLOBE_BIN = slow;
  let ticks = 0;
  const timer = setInterval(() => ticks++, 50);
  try {
    assert.equal((await format('model A end A;')).text, 'x');
  } finally {
    clearInterval(timer);
    if (saved === undefined) delete process.env.GLOBE_BIN;
    else process.env.GLOBE_BIN = saved;
  }
  assert.ok(ticks >= 5, `待つ間に動いた回数 ${ticks}`);
});

// S388: 画面にテーマの切り替え（明・暗・OS）とフレームワークの表示（版は Astro.generator）がある。ページはビルドせず源を読む
test('画面にテーマの切り替えとフレームワークの表示がある', () => {
  const page = readFileSync(fileURLToPath(new URL('../src/pages/index.astro', import.meta.url)), 'utf8');
  assert.ok(page.includes("id='gm-theme'") && page.includes("class='gm-fw'") && page.includes('{Astro.generator}'));
});

// S398: Astro の公式のロゴ（press ページ。無改変で、アプリのアイコンにしない）。明暗で 2 つを切り替え、正は Svelte の assets/logos/。名前は title・aria-label で読める
test('フレームワークの表示は Astro の公式ロゴの写しで、名前が title と aria-label にある', () => {
  const page = readFileSync(fileURLToPath(new URL('../src/pages/index.astro', import.meta.url)), 'utf8');
  assert.ok(page.includes("title={`Built with ${Astro.generator}`}") && page.includes("aria-label={`Built with ${Astro.generator}`}"));
  for (const f of ['astro-logo-on-light.svg', 'astro-logo-on-dark.svg']) {
    const logo = fileURLToPath(new URL(`../../../Svelte/src/assets/logos/${f}`, import.meta.url));
    if (existsSync(logo)) assert.ok(page.includes(readFileSync(logo, 'utf8').trim()), f);
  }
  assert.ok(!/<link[^>]*rel=['"]icon/.test(page)); // アプリのアイコンにしない
});
