import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// S400: 利用条件を確かめていない公式ロゴ（data/logos/。mise run logos:fetch）は、dev と preview のサーバが /__local-logos/<名前>.svg で配るだけ。
// dist には決して入れない（public/ にも import にも置かない。build の経路ではこのプラグインは動かない）。無ければ 404 で、画面は自作の表示に戻る
const LOGOS_DIR = process.env.GLOBE_LOGOS_DIR ?? resolve(dirname(fileURLToPath(import.meta.url)), "../../../data/logos");
export const localLogos = () => {
  const mw = async (req, res, next) => {
    const m = /^\/__local-logos\/(tauri)\.svg$/.exec((req.url ?? "").split("?")[0]); // 名前は固定の一覧だけ（パスの外へ出ない）
    if (!m) return next();
    try {
      res.setHeader("Content-Type", "image/svg+xml");
      res.setHeader("X-Content-Type-Options", "nosniff");
      res.setHeader("Content-Security-Policy", "default-src 'none'; sandbox");
      res.end(await readFile(resolve(LOGOS_DIR, `${m[1]}.svg`)));
    } catch {
      res.statusCode = 404;
      res.end();
    }
  };
  return { name: "globe-local-logos", configureServer: (s) => void s.middlewares.use(mw), configurePreviewServer: (s) => void s.middlewares.use(mw) };
};

