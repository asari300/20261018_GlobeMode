// ビルド時（Node）だけ読む。案の置き場所は設定 1 か所: 環境変数 REVIEW_VARIANTS_DIR、無ければ doc/design/variants、
// それも無ければ試験の見本（tests/fixtures。画面に「見本」と出す）
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { validateManifest, type Manifest } from './manifest.ts';

// ビルドすると import.meta.url は dist/ の中を指すので、起動したフォルダ（src/Astro/review。pnpm のスクリプトの cwd）から辿る
const real = resolve(process.cwd(), '../../../doc/design/variants');
const sample = resolve(process.cwd(), 'tests/fixtures');

export function variantsDir(): { dir: string; isSample: boolean } {
  const env = process.env.REVIEW_VARIANTS_DIR;
  if (env) return { dir: resolve(env), isSample: false };
  if (existsSync(resolve(real, 'manifest.json'))) return { dir: real, isSample: false };
  console.warn(`[review] ${real}/manifest.json が無いので、見本（tests/fixtures）で動かす`);
  return { dir: sample, isSample: true };
}

export function loadManifest(): { manifest: Manifest; dir: string; isSample: boolean } {
  const { dir, isSample } = variantsDir();
  const path = resolve(dir, 'manifest.json');
  let raw: unknown;
  try {
    raw = JSON.parse(readFileSync(path, 'utf8'));
  } catch (e) {
    throw new Error(`${path} を読めない: ${(e as Error).message}`);
  }
  try {
    return { manifest: validateManifest(raw), dir, isSample };
  } catch (e) {
    throw new Error(`${path} の誤り:\n${(e as Error).message}`);
  }
}
