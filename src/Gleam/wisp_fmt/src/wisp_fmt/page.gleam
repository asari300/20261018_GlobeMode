//// 画面（1 ページ、日本語、外部 CDN なし）。属性は ' で囲む（Gleam の文字列の中で \ を使わないため）。

pub fn html() -> String {
  "<!doctype html>
<html lang='ja'>
<head>
<meta charset='utf-8'>
<meta name='viewport' content='width=device-width, initial-scale=1'>
<title>GlobeMode 整形・lint（Gleam）</title>
<style>
body { font-family: system-ui, sans-serif; margin: 0 auto; max-width: 960px; padding: 16px; }
textarea { width: 100%; box-sizing: border-box; font-family: ui-monospace, monospace; font-size: 14px; }
.row { margin: 8px 0; }
button { margin-right: 8px; padding: 6px 14px; }
#err { color: var(--err); white-space: pre-wrap; }
table { border-collapse: collapse; width: 100%; margin-top: 8px; }
th, td { border: 1px solid var(--line); padding: 4px 8px; text-align: left; font-size: 14px; }
</style>
<!-- S388: 配色の変数。値の正は src/Svelte/src/theme.css（doc/web-apps.md の 2.1）。明・暗・OS に合わせるの 3 択 -->
<style>
:root { color-scheme: light; --bg: #fff; --fg: #1b1b1b; --muted: #555; --border: #888; --line: #ddd; --hover: #eef; --accent: #2563eb; --err: #b00020; }
@media (prefers-color-scheme: dark) { :root:not([data-theme='light']) { color-scheme: dark; --bg: #0d1117; --fg: #e6edf3; --muted: #9aa7b4; --border: #5a626d; --line: #30363d; --hover: #1f2937; --accent: #58a6ff; --err: #ff7b8a; } }
:root[data-theme='dark'] { color-scheme: dark; --bg: #0d1117; --fg: #e6edf3; --muted: #9aa7b4; --border: #5a626d; --line: #30363d; --hover: #1f2937; --accent: #58a6ff; --err: #ff7b8a; }
body { background: var(--bg); color: var(--fg); padding-bottom: 40px; }
textarea, select { background: var(--bg); color: var(--fg); border: 1px solid var(--border); }
:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.gm-bar { position: fixed; right: 8px; bottom: 6px; display: flex; gap: 8px; align-items: center; font-size: 12px; color: var(--muted); background: var(--bg); border: 1px solid var(--line); border-radius: 4px; padding: 2px 6px; }
.gm-fw { display: inline-flex; gap: 4px; align-items: center; }
.gm-fw text { fill: var(--bg); }
/* S400: 手元の data/logos に公式ロゴがあれば /gm-logo.svg が返り、自作のアイコンと入れ替わる（無ければ 404 で何も変わらない） */
.gm-logo { height: 14px; width: auto; background: #fff; border-radius: 3px; padding: 1px 3px; }
</style>
<script>try { const t = localStorage.getItem('globe-mode.theme'); if (t === 'light' || t === 'dark') document.documentElement.dataset.theme = t; } catch (e) {}</script>
</head>
<body>
<h1>Modelica の整形・lint</h1>
<p>GlobeMode の整形器と lint を、Gleam（wisp + mist）から CLI <code>globe</code> を呼んで使います。</p>

<div class='row'>
<label>Modelica のファイル（.mo）: <input type='file' id='file' accept='.mo'></label>
</div>
<textarea id='source' name='source' rows='12' placeholder='ここに Modelica のコードを貼る'></textarea>

<div class='row'>
<label>インデント: <select id='indent'><option value='2' selected>2</option><option value='4'>4</option></select></label>
<label><input type='checkbox' id='origin' checked> origin = {0, 0} を足す</label>
</div>

<div class='row'>
<button id='fmt' type='button'>整形</button>
<button id='lint' type='button'>lint</button>
</div>

<div id='err'></div>

<h2>整形の結果</h2>
<textarea id='out' name='output' rows='12' readonly></textarea>
<div class='row'><button id='back' type='button'>入力へ戻す</button></div>

<h2>lint の結果</h2>
<table>
<thead><tr><th>規則</th><th>行</th><th>桁</th><th>メッセージ</th></tr></thead>
<tbody id='lint-rows'></tbody>
</table>

<script>
const $ = (id) => document.getElementById(id);

function showError(message) {
  $('err').textContent = message || '';
}

function post(path, body) {
  return fetch(path, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body)
  }).then((r) => r.json().then((j) => ({ status: r.status, body: j })));
}

$('file').onchange = (e) => {
  const f = e.target.files[0];
  if (!f) return;
  const reader = new FileReader();
  reader.onload = () => { $('source').value = reader.result; };
  reader.readAsText(f);
};

$('fmt').onclick = () => {
  showError('');
  post('/api/format', {
    text: $('source').value,
    indent: Number($('indent').value),
    insert_origin: $('origin').checked
  }).then(({ body }) => {
    if (body.ok) {
      $('out').value = body.text;
    } else {
      showError(body.error);
    }
  }).catch((e) => showError(String(e)));
};

$('lint').onclick = () => {
  showError('');
  post('/api/lint', { text: $('source').value }).then(({ status, body }) => {
    if (status !== 200) {
      showError(body.error);
      return;
    }
    const tbody = $('lint-rows');
    tbody.textContent = '';
    for (const m of body.messages) {
      const tr = document.createElement('tr');
      for (const v of [m.rule, m.line, m.column, m.message]) {
        const td = document.createElement('td');
        td.textContent = String(v);
        tr.appendChild(td);
      }
      tbody.appendChild(tr);
    }
  }).catch((e) => showError(String(e)));
};

$('back').onclick = () => {
  $('source').value = $('out').value;
};
</script>
<footer class='gm-bar'>
<select id='gm-theme' aria-label='テーマ' title='テーマ'><option value='auto'>OS に合わせる</option><option value='light'>明</option><option value='dark'>暗</option></select>
<span class='gm-fw' title='フレームワーク: Gleam wisp'><svg width='16' height='16' viewBox='0 0 16 16' aria-hidden='true'><rect width='16' height='16' rx='3' fill='currentColor'/><text x='8' y='12' text-anchor='middle' font-size='9' font-weight='700' font-family='sans-serif'>W</text></svg><img class='gm-logo' src='/gm-logo.svg' alt='' hidden onload='this.hidden=false;this.previousElementSibling.remove()'>Gleam wisp</span>
</footer>
<script>
(() => {
  const root = document.documentElement, sel = document.getElementById('gm-theme');
  sel.value = root.dataset.theme || 'auto';
  sel.addEventListener('change', () => {
    if (sel.value === 'auto') delete root.dataset.theme; else root.dataset.theme = sel.value;
    try { localStorage.setItem('globe-mode.theme', sel.value); } catch (e) {}
  });
})();
</script>
</body>
</html>
"
}
