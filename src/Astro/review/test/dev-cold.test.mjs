// 冷えた cache で `astro dev` を起動しても全経路が 200 になること（S399）。
// astro 7.4.4〜7.4.8 は、初回（依存の最適化の cache が無い）の起動だけ全経路が 500
// 「Unexpectedly unable to find a component instance for route」になった。7.4.9 以降で直る
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const freePort = () =>
  new Promise((resolve) => {
    const s = createServer().listen(0, '127.0.0.1', () => {
      const { port } = s.address();
      s.close(() => resolve(port));
    });
  });

test('冷えた cache の astro dev で / ・ /stage/ ・ /v/V001/ が 200', { timeout: 60_000 }, async () => {
  const cache = mkdtempSync(join(tmpdir(), 'review-vite-'));
  const port = await freePort();
  // --ignore-lock: 使用中の dev サーバ（4322）と別に、前面で動かす（止めるのはこの試験）
  const dev = spawn(process.execPath, ['node_modules/astro/bin/astro.mjs', 'dev', '--ignore-lock', '--host', '127.0.0.1', '--port', String(port)], {
    env: { ...process.env, REVIEW_CACHE_DIR: cache },
    stdio: 'ignore',
  });
  try {
    const get = async (p) => (await fetch(`http://127.0.0.1:${port}${p}`)).status;
    let status;
    for (let i = 0; i < 100 && status === undefined; i++) {
      status = await get('/').catch(() => undefined); // 起動するまで接続が拒まれる
      if (status === undefined) await new Promise((r) => setTimeout(r, 300));
    }
    assert.equal(status, 200, '/');
    for (const p of ['/stage/', '/v/V001/']) assert.equal(await get(p), 200, p);
  } finally {
    dev.kill();
    rmSync(cache, { recursive: true, force: true });
  }
});
