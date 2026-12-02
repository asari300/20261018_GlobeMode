import { defineConfig } from 'astro/config';
import svelte from '@astrojs/svelte';

// 静的サイト（サーバは要らない）。fmt（4321）と同時に起動できるようポートを分ける
export default defineConfig({
  integrations: [svelte()],
  server: { port: 4322 },
  devToolbar: { enabled: false },
});
