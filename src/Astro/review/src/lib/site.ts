// ビルド時に 1 回だけ読む manifest（.astro から使う）
import { loadManifest } from './load.ts';

export const { manifest, dir: variantsDirPath, isSample } = loadManifest();
