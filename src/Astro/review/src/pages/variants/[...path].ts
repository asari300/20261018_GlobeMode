// 案の置き場（manifest.json のあるフォルダ）の中身を /variants/ で配る。manifest.json 自体は配らない
import { readdirSync, readFileSync } from 'node:fs';
import { extname, join } from 'node:path';
import { variantsDirPath } from '../../lib/site.ts';

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json',
  '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.webp': 'image/webp', '.woff2': 'font/woff2',
};

function walk(dir: string, rel = ''): string[] {
  return readdirSync(join(dir, rel), { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(dir, join(rel, e.name)) : e.isFile() && e.name !== 'manifest.json' && extname(e.name) in TYPES ? [join(rel, e.name)] : [],
  );
}

export function getStaticPaths() {
  return walk(variantsDirPath).map((path) => ({ params: { path } }));
}

export function GET({ params }: { params: { path: string } }) {
  const body = readFileSync(join(variantsDirPath, params.path));
  return new Response(body, { headers: { 'Content-Type': TYPES[extname(params.path)] } });
}
