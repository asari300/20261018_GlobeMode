// GlobeMode の各 UI。名前・フレームワーク・手元で起動するコマンド・既定の URL（doc/web-apps.md の 5 章と各 README から）。
// URL は localhost だけ（外部の URL は iframe に開かない。apps.test.mjs が確かめる）
export type App = { id: string; name: string; framework: string; dir: string; command: string; url: string };

export const APPS: App[] = [
  { id: 'svelte', name: 'ブラウザ版（本体の UI）', framework: 'Svelte', dir: 'リポジトリのルート', command: 'mise run ui:preview', url: 'http://localhost:4173/' },
  { id: 'leptos', name: 'Leptos 版（試験版）', framework: 'Leptos', dir: 'リポジトリのルート', command: 'mise run leptos:build && python3 -m http.server 4175 -d src/Rust/apps/experimental/leptos/dist', url: 'http://localhost:4175/' },
  { id: 'dioxus', name: 'Dioxus 版（試験版）', framework: 'Dioxus', dir: 'リポジトリのルート', command: 'mise run dioxus:build && python3 -m http.server 4176 -d src/Rust/apps/experimental/dioxus/dist', url: 'http://localhost:4176/' },
  { id: 'axum', name: '整形・lint（axum）', framework: 'Rust / axum', dir: 'src/Rust/apps/web-axum', command: 'PORT=8081 cargo run', url: 'http://127.0.0.1:8081/' },
  { id: 'actix', name: '整形・lint（actix-web）', framework: 'Rust / actix-web', dir: 'src/Rust/apps/web-actix', command: 'PORT=8082 cargo run', url: 'http://127.0.0.1:8082/' },
  { id: 'rocket', name: '整形・lint（Rocket）', framework: 'Rust / Rocket', dir: 'src/Rust/apps/web-rocket', command: 'cargo run', url: 'http://127.0.0.1:8000/' },
  { id: 'loco', name: '整形・lint（loco）', framework: 'Rust / loco', dir: 'src/Rust/apps/web-loco', command: 'CARGO_BUILD_JOBS=2 cargo run', url: 'http://127.0.0.1:8080/' },
  { id: 'phoenix', name: '整形・lint（Phoenix）', framework: 'Elixir / Phoenix', dir: 'src/Elixir/phoenix_fmt', command: 'mise exec -- mix deps.get && mise exec -- mix phx.server', url: 'http://localhost:4000/' },
  { id: 'wisp', name: '整形・lint（Gleam wisp）', framework: 'Gleam / wisp', dir: 'src/Gleam/wisp_fmt', command: 'PORT=8083 mise exec -- gleam run', url: 'http://localhost:8083/' },
  { id: 'fastapi', name: '整形・lint（FastAPI）', framework: 'Python / FastAPI', dir: 'src/Python/fastapi_fmt', command: 'uv sync && uv run uvicorn app:app --port 8084', url: 'http://127.0.0.1:8084/' },
  { id: 'astro-fmt', name: '整形・lint（Astro）', framework: 'TypeScript / Astro', dir: 'src/Astro/fmt', command: 'mise exec -- pnpm install && mise exec -- pnpm dev', url: 'http://localhost:4321/' },
  { id: 'streamlit', name: '整形・lint（Streamlit）', framework: 'Python / Streamlit', dir: 'src/Python/streamlit', command: 'uv sync && uv run streamlit run fmt_app.py --server.port 8501', url: 'http://localhost:8501/' },
  { id: 'marimo', name: '整形・lint（marimo）', framework: 'Python / marimo', dir: 'リポジトリのルート', command: 'uv run marimo run src/Python/marimo/fmt_app.py --port 2718', url: 'http://localhost:2718/' },
];

export const isLocal = (url: string) => ['localhost', '127.0.0.1'].includes(new URL(url).hostname);
