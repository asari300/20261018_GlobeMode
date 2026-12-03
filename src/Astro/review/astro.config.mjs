import { defineConfig } from 'astro/config';
import svelte from '@astrojs/svelte';

// 静的サイト（サーバは要らない）。fmt（4321）と同時に起動できるようポートを分ける。
// REVIEW_CACHE_DIR は dev の試験が、使用中の node_modules/.vite に触れずに「冷えた cache」を作るためだけ（S399）
export default defineConfig({
  integrations: [svelte()],
  server: { port: 4322 },
  devToolbar: { enabled: false },
  vite: { cacheDir: process.env.REVIEW_CACHE_DIR || undefined },
});
