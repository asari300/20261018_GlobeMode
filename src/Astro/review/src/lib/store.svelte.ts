// 島どうしで共有する採点の状態。保存は localStorage（壊れていたら空から。try/catch）。
// SSR と hydration を合わせるため、最初は空で、各島が onMount で init() を呼ぶ
import { fromJson, MAX_SCORE, toJson, type Scores } from './scoring.ts';

const KEY = 'globe-review-scores-v1';
const THEME_KEY = 'globe-review-variant-theme';

export const store = $state<{ scores: Scores; variantTheme: 'light' | 'dark'; ready: boolean }>({ scores: {}, variantTheme: 'light', ready: false });

const read = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } };
const write = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* 保存できない環境でも画面は動く */ } };

function load() {
  try { store.scores = fromJson(read(KEY) ?? '{}'); } catch { store.scores = {}; }
  store.variantTheme = read(THEME_KEY) === 'dark' ? 'dark' : 'light';
}

export function init() {
  if (store.ready) return;
  load();
  store.ready = true;
  addEventListener('storage', (e) => { if (e.key === KEY || e.key === THEME_KEY) load(); }); // 別のタブの採点を取り込む
}

const save = () => write(KEY, toJson(store.scores));

export function setScore(id: string, axis: string, n: number | null) {
  const e = (store.scores[id] ??= { scores: {}, memo: '' });
  if (n === null) delete e.scores[axis];
  else if (Number.isInteger(n) && n >= 1 && n <= MAX_SCORE) e.scores[axis] = n;
  save();
}

export function setMemo(id: string, memo: string) {
  (store.scores[id] ??= { scores: {}, memo: '' }).memo = memo;
  save();
}

export function merge(scores: Scores) {
  Object.assign(store.scores, scores);
  save();
}

export function setVariantTheme(t: 'light' | 'dark') {
  store.variantTheme = t;
  write(THEME_KEY, t);
}

export { read as readLocal, write as writeLocal };
