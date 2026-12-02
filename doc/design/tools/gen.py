#!/usr/bin/env python3
"""S387: UI デザインの案（配置 10 × スタイル 10 = 100 案）の静的 HTML を作る。標準ライブラリだけ。

使い方（リポジトリの根から）:
  python3 -I doc/design/tools/gen.py            # variants/*.html・variants.json・index.html を書き、コントラストを検査
  python3 -I doc/design/tools/gen.py --only L01  # 配置 1 つだけ（試作用）
  python3 -I doc/design/tools/gen.py --scoring   # scoring.md の雛形も書く（既にあれば書かない＝採点を消さない）

出力: variants/V001〜V100.html・variants.json（各案のメタデータ）・manifest.json（採点の画面 S389 との約束）・index.html
入力: tokens.json（スタイル 10 種の明・暗のトークン）。配置 10 種はこのファイルの LAYOUTS。
コントラスト比（WCAG 2.x）が 4.5 未満の組があれば終了コード 1。
"""

from __future__ import annotations

import html
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DESIGN = HERE.parent
OUT = DESIGN / "variants"
TOKENS = json.loads((HERE / "tokens.json").read_text(encoding="utf-8"))["styles"]

# ---------------------------------------------------------------- コントラスト

def _lum(hexc: str) -> float:
    h = hexc.lstrip("#")
    rgb = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def contrast(a: str, b: str) -> float:
    la, lb = sorted((_lum(a), _lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


# 文字として使う色 × その下の面。4.5 を下回れば落とす
TEXT_PAIRS = [(fg, bg) for fg in ("fg", "muted", "accent", "ok", "warn", "err", "unsup") for bg in ("bg", "surface", "surface2")]
TEXT_PAIRS += [("accent-fg", "accent"), ("sb-fg", "sb-bg"), ("fg", "sel"), ("fg", "hover")]
TEXT_PAIRS += [(s, "code-bg") for s in ("fg", "muted", "syn-kw", "syn-type", "syn-str", "syn-num", "syn-cmt")]
# 線（プロットの系列）は 3 以上（WCAG 1.4.11 の非文字）
LINE_PAIRS = [(p, "surface") for p in ("plot1", "plot2", "plot3")]

assert round(contrast("#000000", "#ffffff"), 1) == 21.0  # 自己検査


def check_style(st: dict) -> list[str]:
    errs = []
    for mode in ("light", "dark"):
        t = st[mode]
        for pairs, need in ((TEXT_PAIRS, 4.5), (LINE_PAIRS, 3.0)):
            for a, b in pairs:
                c = contrast(t[a], t[b])
                if c < need:
                    errs.append(f"{st['id']} {mode}: {a} {t[a]} / {b} {t[b]} = {c:.2f} < {need}")
    return errs


# ---------------------------------------------------------------- 部品（中身は GlobeMode の画面を模す）

def ico(name: str) -> str:
    """自作の単純な線のアイコン（1 セット。UUX-3・BD-2）"""
    p = {
        "open": "M2 5h5l2 2h9v9H2z",
        "save": "M3 3h11l3 3v11H3zM6 3v5h7V3M6 17v-5h8v5",
        "check": "M4 10l4 4 8-9",
        "run": "M6 4l10 6-10 6z",
        "stop": "M5 5h10v10H5z",
        "graph": "M4 15l4-6 4 3 4-8",
        "blt": "M3 3h6v6H3zM11 11h6v6h-6zM11 3h6v6h-6z",
        "stages": "M3 5h14M3 10h10M3 15h6",
        "lin": "M3 17L17 3M3 10h14",
        "fmu": "M4 4h12v12H4zM8 8h4v4H8z",
        "fmt": "M3 5h14M6 10h11M3 15h14",
        "tree": "M4 4h4v4H4zM4 12h4v4H4zM10 6h6M10 14h6",
        "search": "M9 4a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM13 13l4 4",
        "outline": "M4 5h12M7 10h9M7 15h9",
        "gear": "M10 6a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM10 2v3M10 15v3M2 10h3M15 10h3",
        "plot": "M3 3v14h14M5 13c3-6 6-7 11-8",
        "doc": "M5 2h7l4 4v12H5zM12 2v4h4",
        "bug": "M6 7h8v8H6zM3 9h3M14 9h3M3 13h3M14 13h3M8 4l2 3 2-3",
        "home": "M3 10l7-6 7 6v7H3z",
        "sun": "M10 6a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM10 1v2M10 17v2M1 10h2M17 10h2",
        "cmd": "M6 3a3 3 0 1 0 0 6h8a3 3 0 1 0 0-6v14a3 3 0 1 0 0-6H6a3 3 0 1 0 0 6z",
        "diagram": "M2 4h6v5H2zM12 11h6v5h-6zM8 6h3v8h1",
        "lib": "M3 3h3v14H3zM8 3h3v14H8zM13 4l3 1-3 12-3-1z",
    }[name]
    return f'<svg class="i" viewBox="0 0 20 20" aria-hidden="true"><path d="{p}"/></svg>'


ACTIONS = [("open", "開く"), ("save", "保存"), None, ("check", "検査"), ("run", "実行"), None,
           ("graph", "グラフ"), ("blt", "BLT"), ("stages", "段"), ("lin", "線形化"), None, ("fmu", "FMU"), ("fmt", "整形")]


def toolbar(mode: str = "label") -> str:
    """mode: label（文字）・icon（アイコンと短い文字）・iconly（アイコンだけ、名前は aria-label）"""
    out = ['<div class="toolbar" role="toolbar" aria-label="操作">']
    for a in ACTIONS:
        if a is None:
            out.append('<span class="sep" aria-hidden="true"></span>')
            continue
        k, label = a
        cls = ' class="primary"' if k == "run" else ""
        if mode == "label":
            out.append(f"<button{cls}>{label}</button>")
        elif mode == "icon":
            out.append(f"<button{cls}>{ico(k)}<span>{label}</span></button>")
        else:
            out.append(f'<button{cls} aria-label="{label}" title="{label}">{ico(k)}</button>')
    out.append("</div>")
    return "".join(out)


TREE = [
    ("P", "Modelica", True, [
        ("P", "Blocks", False, []),
        ("P", "Electrical", True, [
            ("P", "Analog", True, [
                ("P", "Examples", True, [("M", "ChuaCircuit", False, []), ("M", "CauerLowPassAnalog", False, []), ("M", "Rectifier", False, [])]),
                ("P", "Basic", False, []),
            ]),
        ]),
        ("P", "Mechanics", False, []),
        ("P", "Thermal", False, []),
    ]),
    ("P", "GlobeModeValidation", True, [("M", "Decay", False, []), ("M", "BouncingBall", False, [])]),
    ("P", "ModelicaServices", False, []),
]


def _tree_items(nodes, sel="Decay") -> str:
    out = []
    for kind, name, opened, kids in nodes:
        mark = "▾" if opened else ("▸" if kind == "P" else "")
        cur = ' aria-selected="true" class="cur"' if name == sel else ""
        out.append(f'<li role="treeitem"{cur}{" aria-expanded=" + chr(34) + str(opened).lower() + chr(34) if kind == "P" else ""}>'
                   f'<span class="tw">{mark}</span><span class="k k{kind}" aria-hidden="true">{kind}</span>{name}')
        if opened and kids:
            out.append(f'<ul role="group">{_tree_items(kids, sel)}</ul>')
        out.append("</li>")
    return "".join(out)


def tree(filter_box: bool = True) -> str:
    f = '<input class="filter" placeholder="クラスを絞り込む（例 PID）" aria-label="クラスを絞り込む">' if filter_box else ""
    return f'{f}<ul class="tree" role="tree" aria-label="ライブラリ">{_tree_items(TREE)}</ul>'


def outline() -> str:
    return ('<ul class="outline"><li><span class="k kM">M</span>Decay<ul>'
            '<li><span class="k kp">p</span>k <small>parameter Real</small></li>'
            '<li><span class="k kv">v</span>x <small>状態</small></li>'
            '<li><span class="k ke">=</span>der(x) = -k*x</li></ul></li></ul>')


CODE = [
    '<span class="kw">model</span> <span class="ty">Decay</span> <span class="str">"指数の減衰"</span>',
    '  <span class="kw">parameter</span> <span class="ty">Real</span> k = <span class="num">1</span> <span class="str">"減衰率"</span>;',
    '  <span class="ty">Real</span> x(start = <span class="num">1</span>, fixed = <span class="kw">true</span>);',
    '<span class="kw">equation</span>',
    '  <span class="kw">der</span>(x) = -k * <span class="squig" title="GM-W0201: k に単位が無い">x</span>;',
    '  <span class="cmt">// 実行の区間</span>',
    '  <span class="kw">annotation</span>(experiment(StopTime = <span class="num">5</span>));',
    '<span class="kw">end</span> <span class="ty">Decay</span>;',
]


def editor(tabs: bool = True, extra_tabs: tuple[str, ...] = ()) -> str:
    t = ""
    if tabs:
        names = ["Decay.mo", "ChuaCircuit.mo", *extra_tabs]
        t = '<div class="tabs" role="tablist" aria-label="開いているファイル">' + "".join(
            f'<button role="tab" aria-selected="{str(i == 0).lower()}">{"<span class=dirty aria-label=未保存>●</span> " if i == 0 else ""}{n}</button>'
            for i, n in enumerate(names)) + "</div>"
    lines = "".join(f"<span>{i + 1}</span>" for i in range(len(CODE)))
    body = "\n".join(CODE)
    return f'{t}<div class="code" aria-label="エディタ"><div class="ln" aria-hidden="true">{lines}</div><pre>{body}</pre></div>'


DIAG = [
    ("warn", "GM-W0201", "S3", "warning", "パラメータ k に単位が無い", "unit=\"1/s\" を付けると単位の検査が効く"),
    ("info", "GM-I10001", "S10", "info", "experiment の Interval が無い", "既定の出力の間隔（StopTime/500）を使う"),
    ("unsup", "GM-U0003", "S5", "未対応", "ChuaCircuit: 非線形の代数ループの tearing を 1 つ省いた", "結果は正しいが遅いことがある"),
]


def diagnostics() -> str:
    rows = "".join(
        f'<tr class="{c}"><td><button class="jump">{code}</button></td><td>{st}</td><td>{sev}</td><td>{msg}<div class="dnote">{note}</div></td></tr>'
        for c, code, st, sev, msg, note in DIAG)
    return f'<table class="diag" aria-label="診断"><thead><tr><th>コード</th><th>段</th><th>重さ</th><th>内容</th></tr></thead><tbody>{rows}</tbody></table>'


def messages() -> str:
    """OMEdit 型のメッセージ（すべて・通知・警告・誤り）"""
    tabs = "".join(f'<button role="tab" aria-selected="{str(i == 0).lower()}">{n}</button>'
                   for i, n in enumerate(["すべて 3", "通知 1", "警告 1", "誤り 0"]))
    return f'<div class="tabs small" role="tablist" aria-label="メッセージ">{tabs}</div>{diagnostics()}'


def _plot_path(f, x0, x1, y0, y1, w, h, n=60) -> str:
    pts = []
    for i in range(n + 1):
        t = x0 + (x1 - x0) * i / n
        px = 36 + (w - 46) * (t - x0) / (x1 - x0)
        py = 8 + (h - 30) * (1 - (f(t) - y0) / (y1 - y0))
        pts.append(f"{px:.1f},{py:.1f}")
    return "M" + " L".join(pts)


def plot(w: int = 420, h: int = 200, legend: bool = True) -> str:
    grid = "".join(f'<line class="g" x1="36" x2="{w - 10}" y1="{8 + (h - 30) * k / 4:.1f}" y2="{8 + (h - 30) * k / 4:.1f}"/>' for k in range(5))
    ticks = "".join(f'<text x="30" y="{12 + (h - 30) * k / 4:.1f}" text-anchor="end">{1 - k * 0.5:g}</text>' for k in range(5))
    xt = "".join(f'<text x="{36 + (w - 46) * k / 5:.1f}" y="{h - 6}" text-anchor="middle">{k}</text>' for k in range(6))
    s1 = _plot_path(lambda t: math.exp(-t), 0, 5, -1, 1, w, h)
    s2 = _plot_path(lambda t: -math.exp(-t), 0, 5, -1, 1, w, h)
    s3 = _plot_path(lambda t: 0.8 * math.sin(2.2 * t) * math.exp(-0.4 * t), 0, 5, -1, 1, w, h)
    leg = ('<div class="legend"><span><i class="sw s1"></i>x</span><span><i class="sw s2 dash"></i>der(x)</span>'
           '<span><i class="sw s3 dot"></i>C1.v（ChuaCircuit）</span></div>') if legend else ""
    return (f'<figure class="plot"><svg viewBox="0 0 {w} {h}" role="img" aria-label="Decay の x と der(x)、ChuaCircuit の C1.v の時刻歴">'
            f'{grid}{ticks}{xt}<path class="s s1" d="{s1}"/><path class="s s2 dash" d="{s2}"/><path class="s s3 dot" d="{s3}"/></svg>{leg}</figure>')


def diagram() -> str:
    """ChuaCircuit を模したブロック図（inline SVG）"""
    blk = lambda x, y, lab, sub: (f'<g class="blk"><rect x="{x}" y="{y}" width="64" height="40" rx="3"/>'
                                  f'<text x="{x + 32}" y="{y + 18}" text-anchor="middle">{lab}</text>'
                                  f'<text class="sub" x="{x + 32}" y="{y + 32}" text-anchor="middle">{sub}</text></g>')
    wires = ["M84 50H150", "M214 50H280", "M52 70V130", "M182 70V130", "M312 70V130", "M52 170V190H312V170", "M182 190V210"]
    w = "".join(f'<path class="wire" d="{d}"/>' for d in wires)
    gnd = '<path class="wire" d="M170 210H194M174 216H190M178 222H186"/>'
    b = (blk(20, 30, "L", "L=18") + blk(150, 30, "Ro", "R=12.5e-3") + blk(280, 30, "G", "G=0.565")
         + blk(20, 130, "C1", "C=10") + blk(150, 130, "Nr", "非線形") + blk(280, 130, "C2", "C=100"))
    return (f'<figure class="dia"><svg viewBox="0 0 364 232" role="img" aria-label="ChuaCircuit の図">{w}{gnd}{b}'
            '<circle class="port" cx="84" cy="50" r="3"/><circle class="port" cx="280" cy="50" r="3"/></svg></figure>')


def docs() -> str:
    return ('<div class="docs"><h3>Decay</h3><p>1 次の指数の減衰 <code>der(x) = -k·x</code>。解析解は <code>x(t) = exp(-k·t)</code>。</p>'
            '<dl><dt>k</dt><dd>減衰率（既定 1）</dd><dt>x</dt><dd>状態。start = 1</dd></dl>'
            '<p class="muted">出典: GlobeModeValidation</p></div>')


def simset(compact: bool = False) -> str:
    f = [("ソルバ", '<select aria-label="ソルバ"><option>auto（BDF → dopri45）</option></select>'),
         ("開始", '<input value="0" aria-label="開始時刻" inputmode="decimal">'),
         ("終了", '<input value="5" aria-label="終了時刻" inputmode="decimal">'),
         ("許容誤差", '<input value="1e-6" aria-label="許容誤差" inputmode="decimal">')]
    if not compact:
        f.append(("出力の間隔", '<input placeholder="既定" aria-label="出力の間隔" inputmode="decimal">'))
    return '<div class="simset">' + "".join(f"<label><span>{k}</span>{v}</label>" for k, v in f) + "</div>"


def blt() -> str:
    """BLT（下三角のブロック）の模式"""
    n = 6
    cells = []
    for i in range(n):
        for j in range(n):
            on = j <= i and (i - j) in (0, 1, 3)
            blk = (i in (2, 3) and j in (2, 3))
            if on or blk:
                cls = "cell blk" if blk else "cell"
                cells.append(f'<rect class="{cls}" x="{20 + j * 22}" y="{8 + i * 22}" width="20" height="20"/>')
    return (f'<figure class="bltf"><svg viewBox="0 0 160 145" role="img" aria-label="BLT の行列。2 行 2 列の代数ループが 1 つ">'
            f'<rect class="frame" x="19" y="7" width="133" height="133"/>{"".join(cells)}</svg>'
            '<figcaption>flat 3 → DAE 2 → インデックス 1 → BLT 2 ブロック（ループ 1）→ tearing 1</figcaption></figure>')


def stages() -> str:
    st = [("flat", "変数 3・式 2", "ok"), ("DAE", "状態 1", "ok"), ("インデックス", "1（縮約なし）", "ok"), ("BLT", "ブロック 2", "ok"), ("tearing", "反復変数 0", "ok")]
    return '<ol class="stages">' + "".join(f'<li class="{c}"><b>{a}</b> {b}</li>' for a, b, c in st) + "</ol>"


def welcome() -> str:
    rec = "".join(f'<li><button class="link">{n}</button><small>{p}</small></li>' for n, p in
                  [("Decay.mo", "GlobeModeValidation"), ("ChuaCircuit", "Modelica.Electrical.Analog.Examples"), ("BouncingBall.mo", "GlobeModeValidation")])
    return (f'<div class="welcome"><h2>GlobeMode へようこそ</h2><ol class="steps"><li>モデルを書くか開く（Ctrl+O）</li>'
            f'<li>検査（Ctrl+Shift+Enter）で診断を見る</li><li>実行（Ctrl+Enter）でプロットを見る</li></ol>'
            f'<h3>最近使ったファイル</h3><ul class="recent">{rec}</ul></div>')


# 自作のフレームワークのアイコン（公式ロゴを複製しない。形は汎用の図形＋文字。商標は research に）
FW = [("Svelte", "M4 14c4 2 9-1 8-5S4 5 8 3", "fw-a"), ("Tauri", "M3 5h14v10H3zM3 8h14", "fw-b"), ("wasm", "M4 4h12v12H4zM7 13l1.5-6 1.5 4 1.5-4 1.5 6", "fw-c")]


def fw_chips(text: bool = True) -> str:
    return '<span class="fw" aria-label="使っている枠組み">' + "".join(
        f'<span class="chip {c}" title="UI: {n}"><svg viewBox="0 0 20 20" aria-hidden="true"><path d="{p}"/></svg>{n if text else ""}</span>'
        for n, p, c in FW) + "</span>"


PERSP = [("welcome", "ようこそ", "home"), ("model", "モデリング", "diagram"), ("plot", "プロット", "plot"), ("debug", "デバッグ", "bug")]


def persp_switch(icons: bool = False, cls: str = "") -> str:
    return (f'<span class="persp {cls}" role="group" aria-label="パースペクティブ">' + "".join(
        f'<button data-persp-btn="{k}" aria-pressed="{str(k == "model").lower()}"{" title=" + chr(34) + n + chr(34) + " aria-label=" + chr(34) + n + chr(34) if icons else ""}>{ico(i) if icons else n}</button>'
        for k, n, i in PERSP) + "</span>")


def theme_btn() -> str:
    return f'<button class="themebtn" data-theme-toggle aria-label="明暗を切り替える" title="明暗を切り替える">{ico("sun")}</button>'


def statusbar(left_extra: str = "", persp: bool = True, persp_icons: bool = False) -> str:
    return (f'<footer class="sb"><span class="badge ok">● 実行時: 準備よし</span><span class="badge">検査: Decay OK（警告 1）</span>'
            f'<span>行 5、列 18</span><span>MSL 4.1.0</span>{left_extra}<span class="grow"></span>'
            f'{fw_chips()}{persp_switch(persp_icons) if persp else ""}{theme_btn()}</footer>')


def stage(model_view: str, plot_side: bool = False) -> str:
    """中央の領域。パースペクティブで 4 つの面を切り替える（OMEdit の右下の切り替えに相当）"""
    return (f'<div class="stage">'
            f'<section class="view" data-v="welcome" aria-label="ようこそ">{welcome()}</section>'
            f'<section class="view" data-v="model" aria-label="モデリング">{model_view}</section>'
            f'<section class="view" data-v="plot" aria-label="プロット"><div class="plotview">{plot(640, 300)}<div class="vars"><h4>変数</h4>'
            f'<label><input type="checkbox" checked> x</label><label><input type="checkbox" checked> der(x)</label><label><input type="checkbox" checked> C1.v</label></div></div></section>'
            f'<section class="view" data-v="debug" aria-label="デバッグ"><div class="debugview">{blt()}{stages()}</div></section>'
            f"</div>")


def panel(title: str, body: str, cls: str = "", tools: str = "") -> str:
    return f'<section class="panel {cls}" aria-label="{title}"><h2 class="ph">{title}{tools}</h2><div class="pb">{body}</div></section>'


# ---------------------------------------------------------------- 配置 10 種（DOM が違う）

def L01() -> str:
    """Rumoca 型: 左に PROJECT・EXPLORER・OUTLINE、中央にタブのエディタ、下に OUTPUT / ERRORS、右上に主操作"""
    side = (panel("プロジェクト", '<div class="btnrow"><button>新規</button><button>例</button><button>フォルダを開く</button></div>'
                  '<label class="row"><span>ライブラリ</span><select aria-label="ライブラリ"><option>MSL 4.1.0</option></select></label>', "proj")
            + panel("エクスプローラ", tree(False), "grow") + panel("アウトライン", outline()))
    out_tabs = '<div class="tabs small" role="tablist" aria-label="出力"><button role="tab" aria-selected="false">出力</button><button role="tab" aria-selected="true">誤り・警告 <span class="count">2</span></button></div>'
    return (f'<div class="L01"><header class="top"><b class="brand">GlobeMode</b><span class="crumb">GlobeModeValidation › Decay</span><span class="grow"></span>'
            f'<button>{ico("check")}検査</button><button class="primary">{ico("run")}実行</button></header>'
            f'<aside class="side">{side}</aside>'
            f'<main class="center">{stage(editor())}</main>'
            f'<section class="bottom panel" aria-label="出力">{out_tabs}<span class="badges"><span class="badge ok">実行時: 準備よし</span><span class="badge">検査: Decay</span></span>{diagnostics()}</section>'
            f"{statusbar()}</div>")


def L02() -> str:
    """OMEdit 型: メニューとツールバー、左にライブラリと要素、中央の作業領域、右に説明、下にメッセージ、右下にパースペクティブ"""
    menu = '<nav class="menubar" aria-label="メニュー">' + "".join(f"<button>{m}</button>" for m in ["ファイル", "編集", "表示", "シミュレーション", "FMI", "ツール", "ヘルプ"]) + "</nav>"
    left = panel("ライブラリ", tree(True), "grow") + panel("要素", '<ul class="elems"><li><span class="k kp">p</span>k</li><li><span class="k kv">v</span>x</li></ul>')
    work = f'<div class="viewtabs" role="tablist" aria-label="表示"><button role="tab" aria-selected="false">アイコン</button><button role="tab" aria-selected="true">図</button><button role="tab" aria-selected="false">テキスト</button><button role="tab" aria-selected="false">説明</button></div><div class="split2">{diagram()}{editor(False)}</div>'
    return (f'<div class="L02">{menu}<div class="tb">{toolbar("icon")}</div>'
            f'<aside class="left">{left}</aside><main class="center">{stage(work)}</main>'
            f'<aside class="right">{panel("説明", docs(), "grow")}{panel("実行の設定", simset(True))}</aside>'
            f'<section class="bottom">{panel("メッセージ", messages())}</section>'
            f'{statusbar(persp_icons=False)}</div>')


def L03() -> str:
    """VS Code 型: アクティビティバー、サイドバー、エディタ群、パネル、色付きの状態バー"""
    act = ('<nav class="act" aria-label="アクティビティ">' + "".join(
        f'<button aria-label="{n}" title="{n}"{" aria-pressed=true" if i == 0 else ""}>{ico(k)}</button>'
        for i, (k, n) in enumerate([("lib", "ライブラリ"), ("search", "検索"), ("outline", "アウトライン"), ("run", "実行と設定"), ("plot", "プロット")])) + "</nav>")
    side = f'<aside class="side"><h2 class="ph">ライブラリ</h2>{tree(True)}<h2 class="ph">アウトライン</h2>{outline()}</aside>'
    panel_tabs = '<div class="tabs small" role="tablist" aria-label="パネル"><button role="tab" aria-selected="true">問題 <span class="count">2</span></button><button role="tab" aria-selected="false">プロット</button><button role="tab" aria-selected="false">出力</button><button role="tab" aria-selected="false">段</button></div>'
    return (f'<div class="L03">{act}{side}<main class="center">{stage(editor(True, ("図: ChuaCircuit",)))}</main>'
            f'<section class="bottom" aria-label="パネル">{panel_tabs}<div class="pb split2">{diagnostics()}{plot(380, 150, False)}</div></section>'
            f'{statusbar(persp_icons=True)}</div>')


def L04() -> str:
    """3 ペイン: 木 | エディタ | 結果（設定・プロット・診断）を横に並べ、下の領域を持たない"""
    res = panel("実行の設定", simset(True)) + panel("プロット", plot(360, 180)) + panel("診断", diagnostics(), "grow")
    return (f'<div class="L04"><header class="top"><b class="brand">GlobeMode</b>{toolbar("label")}</header>'
            f'<aside class="left">{panel("ライブラリ", tree(True), "grow")}</aside>'
            f'<main class="center">{stage(editor())}</main><aside class="right">{res}</aside>{statusbar()}</div>')


def L05() -> str:
    """下ドック: 木は細い帯に畳み、エディタを全幅に、下の大きなドックに結果のタブ"""
    dock_tabs = '<div class="tabs" role="tablist" aria-label="結果"><button role="tab" aria-selected="true">プロット</button><button role="tab" aria-selected="false">診断 <span class="count">2</span></button><button role="tab" aria-selected="false">BLT</button><button role="tab" aria-selected="false">段</button><button role="tab" aria-selected="false">線形化</button><span class="grow"></span><button aria-label="ドックを最大化">⤢</button></div>'
    return (f'<div class="L05"><header class="top"><b class="brand">GlobeMode</b>{toolbar("icon")}</header>'
            f'<nav class="rail" aria-label="畳んだ側の帯"><button aria-label="ライブラリを開く" title="ライブラリ">{ico("lib")}</button><button aria-label="アウトライン" title="アウトライン">{ico("outline")}</button></nav>'
            f'<main class="center">{stage(editor())}</main>'
            f'<section class="dock" aria-label="結果">{dock_tabs}<div class="dockbody">{plot(560, 190)}{simset(True)}</div></section>{statusbar()}</div>')


def L06() -> str:
    """右ドック（インスペクタ型）: 左に木、中央はエディタ、右に積んだ設定・プロット・説明"""
    acc = lambda t, b, o: f'<details class="acc"{" open" if o else ""}><summary>{t}</summary><div class="pb">{b}</div></details>'
    right = (acc("実行の設定", simset(), True) + acc("プロット", plot(320, 160, True), True)
             + acc("説明", docs(), False) + acc("診断（2）", diagnostics(), True))
    return (f'<div class="L06"><header class="top"><b class="brand">GlobeMode</b>{toolbar("iconly")}<span class="grow"></span><input class="cmdk" placeholder="コマンド（Ctrl+K）" aria-label="コマンド"></header>'
            f'<aside class="left">{panel("ライブラリ", tree(True), "grow")}</aside><main class="center">{stage(editor())}</main>'
            f'<aside class="right" aria-label="インスペクタ">{right}</aside>{statusbar()}</div>')


def L07() -> str:
    """タブ中心: 何でもタブ（ファイル・図・プロット・BLT）。木はパンくずとポップオーバー"""
    tabs = '<div class="tabs big" role="tablist" aria-label="文書">' + "".join(
        f'<button role="tab" aria-selected="{str(i == 0).lower()}">{ico(k)}{n}</button>'
        for i, (k, n) in enumerate([("doc", "Decay.mo"), ("diagram", "ChuaCircuit 図"), ("plot", "プロット 1"), ("blt", "BLT: Decay"), ("doc", "説明")])) + '<button aria-label="タブを足す">＋</button></div>'
    crumb = '<nav class="crumbs" aria-label="場所"><button>ライブラリ ▾</button>›<button>GlobeModeValidation</button>›<b>Decay</b></nav>'
    model = f'<div class="split2 wide">{editor(False)}<div class="stack">{plot(380, 170, False)}{diagnostics()}</div></div>'
    return (f'<div class="L07"><header class="top"><b class="brand">GlobeMode</b>{crumb}<span class="grow"></span>{toolbar("iconly")}</header>'
            f'{tabs}<main class="center">{stage(model)}</main>{statusbar()}</div>')


def L08() -> str:
    """パースペクティブ切り替え: 上の大きな切り替えで、面ごとに並びが変わる（OMEdit の右下を前に出した）"""
    model = f'<div class="mgrid"><div class="cell tr">{panel("ライブラリ", tree(True), "grow")}</div><div class="cell di">{panel("図", diagram())}</div><div class="cell ed">{panel("テキスト", editor(False))}</div><div class="cell dg">{panel("メッセージ", diagnostics())}</div></div>'
    return (f'<div class="L08"><header class="top"><b class="brand">GlobeMode</b>{persp_switch(False, "big")}<span class="grow"></span>{toolbar("iconly")}</header>'
            f'<main class="center">{stage(model)}</main>{statusbar(persp=False)}</div>')


def L09() -> str:
    """最小: エディタだけを中央に置き、操作はコマンドパレット、結果は右から出る 1 枚"""
    pal = ('<div class="palette" role="dialog" aria-label="コマンドパレット"><input value="実行" aria-label="コマンド">'
           '<ul><li class="cur">実行 <kbd>Ctrl+Enter</kbd></li><li>検査 <kbd>Ctrl+Shift+Enter</kbd></li><li>線形化</li><li>FMU を書き出す</li></ul></div>')
    sheet = f'<aside class="sheet" aria-label="結果">{plot(340, 170)}<p class="final">最後の時刻の値: x = 0.006738</p>{diagnostics()}</aside>'
    return (f'<div class="L09"><header class="top"><b class="brand">GlobeMode</b><span class="crumb">Decay.mo</span><span class="grow"></span>'
            f'<button class="primary">{ico("run")}実行</button><button aria-label="コマンドパレット（Ctrl+K）" title="コマンド（Ctrl+K）">{ico("cmd")}</button></header>'
            f'<main class="center">{stage(editor(False) + pal)}{sheet}</main>{statusbar()}</div>')


def L10() -> str:
    """ベントー（カードの格子）: エディタ・図・プロット・診断・木を大きさの違うカードに"""
    model = (f'<div class="bento"><div class="c tr">{panel("ライブラリ", tree(True), "grow")}</div><div class="c ed">{panel("Decay.mo", editor(False))}</div>'
             f'<div class="c pl">{panel("プロット", plot(360, 170))}</div><div class="c di">{panel("図", diagram())}</div>'
             f'<div class="c ss">{panel("実行の設定", simset(True))}</div><div class="c dg">{panel("診断", diagnostics())}</div></div>')
    return (f'<div class="L10"><header class="top"><b class="brand">GlobeMode</b>{toolbar("icon")}</header>'
            f'<main class="center">{stage(model)}</main>{statusbar()}</div>')


# 評価の軸（manifest.json と scoring.md が同じ順で使う。S389 の採点の画面も読む）
AXES = [
    ("findability", "情報の見つけやすさ", "1: 主な操作（検査・実行）や診断を探すのに迷う / 3: 見回せば見つかる / 5: 初見で目が行く場所にある"),
    ("workspace", "作業領域の広さ", "1: エディタと図が画面の 3 割未満 / 3: 半分ほど / 5: 7 割以上、または一操作で広げられる"),
    ("density", "密度の適切さ", "1: 詰めすぎで読めない、または空きすぎて何度もスクロールする / 3: 普通 / 5: 1 画面に要るものが過不足なく入る"),
    ("readability", "読みやすさ", "1: 文字が小さい・対比が弱い・書体が合わない / 3: 問題なく読める / 5: 長時間でも疲れない"),
    ("theming", "明暗の両立", "1: 片方が明らかに見劣りする / 3: 両方とも使える / 5: 明暗どちらも同じ品質で美しい"),
    ("flow", "モデリングの流れ", "1: 木 → 図 → 実行 → プロットの順に視線と手が行き来する / 3: 大きな迷いは無い / 5: 流れに沿って左上から右下へ進める"),
    ("minimal", "要素の少なさ", "1: 使わない要素が常に見えている / 3: 少し多い / 5: 必要最小限で、残りは畳むかパレットにある"),
    ("identity", "独自性", "1: どこかの製品の複製に見える / 3: 無難 / 5: GlobeMode らしさが一目で分かる"),
    ("feasibility", "実装のしやすさ", "1: App.svelte を作り直す規模 / 3: 部品の分割と CSS で届く / 5: theme.css の差し替えでほぼ済む"),
    ("small", "小さい画面", "1: 390 px 幅で使えない / 3: 縦に積めば使える / 5: 小さい画面でも主な流れが崩れない"),
]

# 助言の札の頭 → 道具の名前（doc/research/ui-design-tools-2026-12-02.md の表と同じ名前）
TOOLS = {"FD": "frontend-design", "UUX": "ui-ux-pro-max", "TASTE": "taste-skill", "WD": "web-designer-plugin",
         "BD": "better-design", "LZ": "layoza", "DM": "design-mcp", "SH": "shadcn-ui-mcp-server"}

LAYOUTS = {
    "L01": ("Rumoca 型", L01, ["UUX-2", "SH-2"], "左に PROJECT・EXPLORER・OUTLINE、下に OUTPUT / ERRORS。要素が少ない"),
    "L02": ("OMEdit 型", L02, ["BD-1", "LZ-7"], "メニュー＋ツールバー、左に木と要素、右に説明、下にメッセージ、右下にパースペクティブ"),
    "L03": ("VS Code 型", L03, ["LZ-8", "SH-2"], "アクティビティバー＋サイドバー＋下パネル。VS Code の拡張と同じ動線"),
    "L04": ("3 ペイン", L04, ["TASTE-2", "LZ-1"], "木・エディタ・結果を横に 3 列。下の領域が無く縦が広い"),
    "L05": ("下ドック", L05, ["LZ-8", "UUX-5"], "木は帯に畳み、エディタ全幅、下の大きなドックに結果のタブ"),
    "L06": ("右ドック（インスペクタ）", L06, ["LZ-4", "LZ-8"], "右に設定・プロット・説明・診断を積む。折りたたみで要素を隠せる"),
    "L07": ("タブ中心", L07, ["FD-3", "WD-2"], "図・プロット・BLT も文書のタブ。木はパンくずから"),
    "L08": ("パースペクティブ切り替え", L08, ["FD-2", "DM-1"], "上の大きな切り替えで面（ようこそ・モデリング・プロット・デバッグ）ごとに並びが変わる"),
    "L09": ("最小（禅）", L09, ["WD-2", "LZ-8", "FD-2"], "エディタだけ。操作はコマンドパレット、結果は右から出る 1 枚"),
    "L10": ("ベントー（カード格子）", L10, ["UUX-6", "WD-4"], "大きさの違うカードを格子に置き、全部を一目で見る"),
}

# ---------------------------------------------------------------- CSS

BUTTONS = {
    "ghost": "button{background:transparent;border-color:transparent}button:hover{background:var(--hover)}",
    "bevel": "button{background:linear-gradient(var(--surface),var(--surface2));border-color:var(--border);box-shadow:var(--shadow)}",
    "solid": "button{background:var(--surface2)}button:hover{background:var(--hover)}",
    "outline": "button{background:var(--surface);border-color:var(--border)}button:hover{background:var(--hover)}",
    "pill": "button{background:var(--surface2);border-color:transparent;border-radius:999px;padding-inline:calc(var(--p)*1.4)}button:hover{background:var(--hover)}",
    "underline": "button{background:transparent;border:0;border-bottom:2px solid transparent;border-radius:0}button:hover{border-bottom-color:var(--fg)}",
}

BASE_CSS = """
*{box-sizing:border-box}html,body{margin:0;height:100%}
body{background:var(--bg);color:var(--fg);font:var(--fs)/1.45 var(--font-ui);overflow:hidden}
h2,h3,h4{font-family:var(--font-head)}
button,input,select{font:inherit;color:var(--fg)}
button{display:inline-flex;align-items:center;gap:.35em;border:var(--bw1) solid var(--line);border-radius:var(--r);padding:calc(var(--p)*.5) var(--p);min-height:24px;cursor:pointer;white-space:nowrap;transition:background-color .15s}
%BUTTON%
button.primary{background:var(--accent);color:var(--accent-fg);border-color:var(--accent)}
button[aria-pressed=true],button[aria-selected=true]{background:var(--sel);border-color:var(--accent)}
input,select{background:var(--surface);border:1px solid var(--border);border-radius:var(--r);padding:calc(var(--p)*.4) calc(var(--p)*.8);min-width:0}
:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
.i{width:1.15em;height:1.15em;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linejoin:round;stroke-linecap:round;flex:none}
.grow{flex:1 1 auto}
.brand{font-weight:700;letter-spacing:.02em;white-space:nowrap}
.top{display:flex;align-items:center;gap:var(--p);padding:calc(var(--p)*.8) var(--p);background:var(--surface);border-bottom:var(--bw1) solid var(--line);min-width:0}
.crumb{color:var(--muted)}
.toolbar{display:flex;align-items:center;gap:calc(var(--p)*.5);flex-wrap:wrap;min-width:0}
.toolbar .sep{width:1px;align-self:stretch;background:var(--line);margin:0 calc(var(--p)*.5)}
.panel{background:var(--surface);border:var(--bw0) solid var(--line);border-radius:var(--r);box-shadow:var(--elev);min-width:0;min-height:0;display:flex;flex-direction:column;overflow:hidden}
.ph{margin:0;font-size:.8em;font-weight:600;letter-spacing:.04em;text-transform:var(--case);color:var(--muted);padding:calc(var(--p)*.7) var(--p);border-bottom:1px solid var(--line);display:flex;gap:.5em;align-items:center}
.pb{padding:calc(var(--p)*.6) var(--p);overflow:auto;min-height:0;flex:1 1 auto;display:flex;flex-direction:column}
.pb>figure,.dockbody>figure{flex:1 1 auto;min-height:0;display:flex;flex-direction:column}.pb>figure>svg,.dockbody>figure>svg{flex:1 1 auto;min-height:0}
.panel.grow{flex:1 1 auto}
.filter{width:100%;margin-bottom:calc(var(--p)*.6)}
ul.tree,ul.tree ul,.outline,.outline ul,.elems,.recent{list-style:none;margin:0;padding:0}
ul.tree ul,.outline ul{padding-left:1.1em}
ul.tree li,.outline li,.elems li{white-space:nowrap;line-height:calc(1.45em + var(--p)*.5)}
li.cur{background:var(--sel);border-radius:var(--r)}
.tw{display:inline-block;width:1em;color:var(--muted)}
.k{display:inline-grid;place-items:center;width:1.25em;height:1.25em;margin-right:.35em;border-radius:3px;font:700 .72em/1 var(--font-code);background:var(--surface2);color:var(--fg);border:1px solid var(--line)}
.kM{color:var(--accent)}.kP{color:var(--muted)}.kp{color:var(--syn-num)}.kv{color:var(--ok)}
small{color:var(--muted)}.muted{color:var(--muted)}
.tabs{display:flex;gap:2px;align-items:flex-end;border-bottom:1px solid var(--line);background:var(--surface2);padding:2px var(--p) 0;overflow:hidden}
.tabs button{border-radius:var(--r) var(--r) 0 0;border:1px solid transparent;border-bottom:0;background:transparent}
.tabs button[aria-selected=true]{background:var(--code-bg);border-color:var(--line);box-shadow:inset 0 2px 0 var(--accent)}
.tabs.small button{padding:2px var(--p)}
.count{background:var(--accent);color:var(--accent-fg);border-radius:999px;padding:0 .45em;font-size:.8em}
.dirty{color:var(--warn)}
.code{display:grid;grid-template-columns:auto 1fr;background:var(--code-bg);font:calc(var(--fs)*.98)/1.65 var(--font-code);overflow:auto;flex:1 1 auto;min-height:0}
.code .ln{display:flex;flex-direction:column;align-items:flex-end;padding:var(--p) calc(var(--p)*.8);color:var(--muted);user-select:none;border-right:1px solid var(--line)}
.code pre{margin:0;padding:var(--p) var(--p);font:inherit;white-space:pre}
.kw{color:var(--syn-kw);font-weight:var(--kw-w)}.ty{color:var(--syn-type)}.str{color:var(--syn-str)}.num{color:var(--syn-num)}.cmt{color:var(--syn-cmt);font-style:italic}
.squig{text-decoration:underline wavy var(--warn);text-underline-offset:3px}
table.diag{width:100%;border-collapse:collapse;font-size:.95em}
.diag th{text-align:left;font-weight:600;color:var(--muted);font-size:.85em;border-bottom:1px solid var(--line);padding:2px calc(var(--p)*.8);position:sticky;top:0;background:var(--surface)}
.diag td{border-bottom:1px solid var(--line);padding:calc(var(--p)*.4) calc(var(--p)*.8);vertical-align:top}
.diag tr.warn td:first-child,.diag tr.warn td:nth-child(3){color:var(--warn)}
.diag tr.unsup td:first-child,.diag tr.unsup td:nth-child(3){color:var(--unsup)}
.diag tr.err td:first-child{color:var(--err)}
.diag .jump{border:0;background:none;padding:0;color:inherit;font:600 .95em var(--font-code);min-height:0}
.dnote{color:var(--muted);font-size:.9em}
figure{margin:0}
.plot svg,.dia svg,.bltf svg{width:100%;height:auto;display:block}
.plot text,.dia text,.bltf text{fill:var(--muted);font:10px var(--font-ui)}
.plot .g{stroke:var(--line);stroke-width:1}
.plot .s{fill:none;stroke-width:2}.s1{stroke:var(--plot1)}.s2{stroke:var(--plot2)}.s3{stroke:var(--plot3)}
.dash{stroke-dasharray:6 4}.dot{stroke-dasharray:2 3}
.legend{display:flex;gap:1em;flex-wrap:wrap;font-size:.85em;color:var(--muted)}
.legend .sw{display:inline-block;width:1.6em;height:0;border-top:2px solid;vertical-align:middle;margin-right:.3em}
.legend .sw.s1{border-color:var(--plot1)}.legend .sw.s2{border-color:var(--plot2);border-top-style:dashed}.legend .sw.s3{border-color:var(--plot3);border-top-style:dotted}
.dia .blk rect{fill:var(--surface2);stroke:var(--fg);stroke-width:1.2}
.dia .blk text{fill:var(--fg);font:600 12px var(--font-ui)}.dia .blk text.sub{fill:var(--muted);font:9px var(--font-code)}
.dia .wire{fill:none;stroke:var(--accent);stroke-width:1.6}.dia .port{fill:var(--accent)}
.bltf .cell{fill:var(--accent)}.bltf .cell.blk{fill:var(--warn)}.bltf .frame{fill:none;stroke:var(--line)}
.bltf figcaption{font-size:.85em;color:var(--muted)}
.docs h3{margin:.2em 0}.docs dl{display:grid;grid-template-columns:auto 1fr;gap:.2em .8em;margin:.4em 0}.docs dt{font-family:var(--font-code)}.docs dd{margin:0}
code{font-family:var(--font-code);background:var(--surface2);padding:0 .25em;border-radius:3px}
.simset{display:grid;grid-template-columns:repeat(auto-fill,minmax(8.5em,1fr));gap:calc(var(--p)*.6)}
.simset label{display:flex;flex-direction:column;gap:2px;font-size:.85em;color:var(--muted)}
.simset input,.simset select{color:var(--fg);font-size:1.1em;font-variant-numeric:tabular-nums}
.stages{margin:0;padding-left:1.4em}.stages li{padding:2px 0}.stages li.ok::marker{color:var(--ok)}
.sb{display:flex;align-items:center;gap:calc(var(--p)*1.2);padding:2px var(--p);background:var(--sb-bg);color:var(--sb-fg);font-size:.85em;min-width:0;overflow:hidden;white-space:nowrap}
.sb button{color:var(--sb-fg);background:transparent;border-color:transparent;padding:1px calc(var(--p)*.6);min-height:22px}
.sb button[aria-pressed=true]{background:transparent;border-color:currentColor}
.badge{border:1px solid currentColor;border-radius:999px;padding:0 .6em}
.fw{display:inline-flex;gap:.6em}
.chip{display:inline-flex;align-items:center;gap:.25em}
.chip svg{width:1.1em;height:1.1em;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.persp{display:inline-flex;border:1px solid currentColor;border-radius:var(--r);overflow:hidden}
.persp button{border:0;border-radius:0}
.sb .persp button[aria-pressed=true]{background:var(--sb-fg);color:var(--sb-bg)}
.stage{position:relative;min-height:0;min-width:0;display:flex;flex-direction:column;flex:1 1 auto;overflow:hidden}
.view{display:none;flex:1 1 auto;min-height:0;flex-direction:column;overflow:auto}
body[data-persp=welcome] .view[data-v=welcome],body[data-persp=model] .view[data-v=model],body[data-persp=plot] .view[data-v=plot],body[data-persp=debug] .view[data-v=debug]{display:flex}
.welcome{padding:calc(var(--p)*3);max-width:44em}.welcome h2{margin-top:0}
.steps{padding-left:1.4em}.recent li{display:flex;gap:1em;align-items:baseline;padding:2px 0}
button.link{border:0;background:none;color:var(--accent);padding:0;text-decoration:underline}
.plotview{display:grid;grid-template-columns:1fr 12em;gap:var(--p);padding:var(--p)}.plotview .plot svg{max-height:62vh}
.vars{display:flex;flex-direction:column;gap:.3em}.vars h4{margin:0}
.debugview{display:grid;grid-template-columns:minmax(0,22em) 1fr;gap:calc(var(--p)*2);padding:calc(var(--p)*2);align-items:start}
.split2{display:grid;grid-template-columns:1fr 1fr;gap:var(--p);min-height:0;flex:1 1 auto}
.split2>*{min-width:0;min-height:0;overflow:auto}
.btnrow{display:flex;flex-wrap:wrap;gap:4px;margin-bottom:var(--p)}
.row{display:flex;gap:.5em;align-items:center;font-size:.9em;color:var(--muted)}
.final{color:var(--muted);font-variant-numeric:tabular-nums}
kbd{font:.85em var(--font-code);border:1px solid var(--line);border-radius:3px;padding:0 .3em;color:var(--muted)}
@media (prefers-reduced-motion:reduce){*{transition:none!important}}
"""

PATTERN = {
    "none": "",
    "grid": ".dia,.view[data-v=welcome]{background-image:linear-gradient(var(--line) 1px,transparent 1px),linear-gradient(90deg,var(--line) 1px,transparent 1px);background-size:24px 24px;background-color:var(--bg)}",
}

LAYOUT_CSS = {
    "L01": """.L01{display:grid;height:100vh;grid-template:auto 1fr minmax(9em,30%) auto/15.5em 1fr;grid-template-areas:"top top" "side center" "side bottom" "sb sb"}
.L01 .top{grid-area:top}.L01 .side{grid-area:side;display:flex;flex-direction:column;gap:var(--p);padding:var(--p);background:var(--surface2);border-right:1px solid var(--line);overflow:hidden}
.L01 .center{grid-area:center;display:flex;flex-direction:column;min-height:0}.L01 .bottom{grid-area:bottom;border-radius:0;border-width:1px 0 0}
.L01 .bottom .badges{position:absolute;right:var(--p);margin-top:-1.9em;display:flex;gap:.5em;font-size:.8em;color:var(--muted)}.L01 .bottom{position:relative;overflow:auto}
.L01 .sb{grid-area:sb}.L01 .proj .pb{flex:none}""",
    "L02": """.L02{display:grid;height:100vh;grid-template:auto auto 1fr minmax(8em,26%) auto/15em 1fr 15em;grid-template-areas:"menu menu menu" "tb tb tb" "left center right" "left bottom right" "sb sb sb";gap:2px;background:var(--bg)}
.L02 .menubar{grid-area:menu;display:flex;background:var(--surface);border-bottom:1px solid var(--line)}.L02 .menubar button{border:0;background:none;border-radius:0;box-shadow:none}
.L02 .tb{grid-area:tb;padding:3px var(--p);background:var(--surface2);border-bottom:1px solid var(--line)}
.L02 .left,.L02 .right{display:flex;flex-direction:column;gap:2px;min-height:0}.L02 .left{grid-area:left}.L02 .right{grid-area:right}
.L02 .center{grid-area:center;display:flex;flex-direction:column;background:var(--surface);border:1px solid var(--line);min-height:0}
.L02 .viewtabs{display:flex;gap:2px;padding:2px;background:var(--surface2);border-bottom:1px solid var(--line)}
.L02 .bottom{grid-area:bottom;display:flex;min-height:0}.L02 .bottom .panel{flex:1}.L02 .sb{grid-area:sb}
.L02 .split2{grid-template-columns:1.2fr 1fr;padding:var(--p)}""",
    "L03": """.L03{display:grid;height:100vh;grid-template:1fr minmax(10em,32%) auto/3.2em 16em 1fr;grid-template-areas:"act side center" "act side bottom" "sb sb sb"}
.L03 .act{grid-area:act;display:flex;flex-direction:column;align-items:center;gap:4px;padding-top:6px;background:var(--surface2);border-right:1px solid var(--line)}
.L03 .act button{border:0;background:none;padding:8px;border-radius:var(--r);box-shadow:none}.L03 .act button[aria-pressed=true]{box-shadow:inset 2px 0 0 var(--accent);background:var(--hover)}
.L03 .side{grid-area:side;background:var(--surface);border-right:1px solid var(--line);overflow:auto;padding:0 var(--p) var(--p)}.L03 .side .ph{padding-inline:0}
.L03 .center{grid-area:center;display:flex;flex-direction:column;min-height:0}
.L03 .bottom{grid-area:bottom;display:flex;flex-direction:column;border-top:1px solid var(--line);background:var(--surface);min-height:0}
.L03 .sb{grid-area:sb;background:var(--accent);color:var(--accent-fg)}.L03 .sb button{color:var(--accent-fg)}.L03 .sb .persp button[aria-pressed=true]{background:var(--accent-fg);color:var(--accent)}""",
    "L04": """.L04{display:grid;height:100vh;grid-template:auto 1fr auto/minmax(12em,18%) 1fr minmax(18em,30%);grid-template-areas:"top top top" "left center right" "sb sb sb";gap:var(--p)}
.L04 .top{grid-area:top}.L04 .left{grid-area:left;display:flex;min-height:0;padding-left:var(--p)}.L04 .left .panel{flex:1}
.L04 .center{grid-area:center;display:flex;flex-direction:column;min-height:0;border:var(--bw0) solid var(--line);border-radius:var(--r);overflow:hidden;background:var(--surface)}
.L04 .right{grid-area:right;display:flex;flex-direction:column;gap:var(--p);min-height:0;padding-right:var(--p);overflow:auto}.L04 .sb{grid-area:sb}""",
    "L05": """.L05{display:grid;height:100vh;grid-template:auto 1fr minmax(12em,40%) auto/2.8em 1fr;grid-template-areas:"top top" "rail center" "rail dock" "sb sb"}
.L05 .top{grid-area:top}.L05 .rail{grid-area:rail;display:flex;flex-direction:column;gap:4px;padding:6px 4px;background:var(--surface2);border-right:1px solid var(--line)}
.L05 .rail button{border:0;background:none;box-shadow:none;padding:6px}
.L05 .center{grid-area:center;display:flex;flex-direction:column;min-height:0}
.L05 .dock{grid-area:dock;display:flex;flex-direction:column;border-top:2px solid var(--accent);background:var(--surface);min-height:0}
.L05 .dockbody{flex:1 1 auto;grid-template-rows:minmax(0,1fr);display:grid;grid-template-columns:1fr 16em;gap:var(--p);padding:var(--p);overflow:auto;min-height:0}.L05 .dockbody .simset{grid-template-columns:1fr;align-content:start}.L05 .sb{grid-area:sb}""",
    "L06": """.L06{display:grid;height:100vh;grid-template:auto 1fr auto/14em 1fr 22em;grid-template-areas:"top top top" "left center right" "sb sb sb"}
.L06 .top{grid-area:top}.L06 .cmdk{width:16em}.L06 .left{grid-area:left;display:flex;min-height:0}.L06 .left .panel{flex:1;border-radius:0;border-width:0 1px 0 0}
.L06 .center{grid-area:center;display:flex;flex-direction:column;min-height:0}
.L06 .right{grid-area:right;overflow:auto;background:var(--surface);border-left:1px solid var(--line)}
.L06 .acc{border-bottom:1px solid var(--line)}.L06 .acc summary{cursor:pointer;padding:calc(var(--p)*.8) var(--p);font-weight:600;font-size:.9em;text-transform:var(--case);letter-spacing:.03em}
.L06 .sb{grid-area:sb}""",
    "L07": """.L07{display:grid;height:100vh;grid-template:auto auto 1fr auto/1fr;grid-template-areas:"top" "tabs" "center" "sb"}
.L07 .top{grid-area:top}.L07 .crumbs{display:flex;align-items:center;gap:.3em;color:var(--muted)}.L07 .crumbs button{border:0;background:none;box-shadow:none;padding:2px 4px}
.L07 .tabs.big{grid-area:tabs;padding-top:6px}.L07 .tabs.big button{padding:calc(var(--p)*.8) calc(var(--p)*1.5)}
.L07 .center{grid-area:center;display:flex;flex-direction:column;min-height:0;background:var(--code-bg)}
.L07 .split2.wide{grid-template-columns:3fr 2fr;gap:0}.L07 .stack{border-left:1px solid var(--line);padding:var(--p);display:flex;flex-direction:column;gap:var(--p);background:var(--surface)}.L07 .sb{grid-area:sb}""",
    "L08": """.L08{display:grid;height:100vh;grid-template:auto 1fr auto/1fr;grid-template-areas:"top" "center" "sb"}
.L08 .top{grid-area:top}.L08 .persp.big{border-color:var(--line);margin-left:var(--p)}.L08 .persp.big button{padding:calc(var(--p)*.7) calc(var(--p)*1.6);font-weight:600}
.L08 .persp.big button[aria-pressed=true]{background:var(--accent);color:var(--accent-fg)}
.L08 .center{grid-area:center;display:flex;flex-direction:column;min-height:0;padding:var(--p)}
.L08 .mgrid{display:grid;flex:1;min-height:0;gap:var(--p);grid-template:1.3fr 1fr/15em 1.3fr 1fr;grid-template-areas:"tr di ed" "tr dg dg"}
.L08 .cell{display:flex;min-height:0;min-width:0}.L08 .cell>.panel{flex:1}.L08 .tr{grid-area:tr}.L08 .di{grid-area:di}.L08 .ed{grid-area:ed}.L08 .dg{grid-area:dg}.L08 .sb{grid-area:sb}""",
    "L09": """.L09{display:grid;height:100vh;grid-template:auto 1fr auto/1fr;grid-template-areas:"top" "center" "sb"}
.L09 .top{grid-area:top;background:transparent;border:0}.L09 .center{grid-area:center;position:relative;display:flex;min-height:0;padding:0 calc(var(--p)*3) var(--p)}
.L09 .stage{max-width:56em;margin:0 auto;width:100%}.L09 .view[data-v=model]{position:relative}.L09 .code{border:1px solid var(--line);border-radius:var(--r);font-size:calc(var(--fs)*1.08)}
.L09 .palette{position:absolute;top:2.5em;left:50%;transform:translateX(-50%);width:min(30em,90%);background:var(--surface);border:1px solid var(--border);border-radius:var(--r);box-shadow:0 8px 28px rgba(0,0,0,.25);padding:var(--p)}
.L09 .palette input{width:100%}.L09 .palette ul{list-style:none;margin:.4em 0 0;padding:0}.L09 .palette li{display:flex;justify-content:space-between;padding:4px 6px;border-radius:var(--r)}.L09 .palette li.cur{background:var(--sel)}
.L09 .sheet{width:24em;flex:none;margin-left:var(--p);background:var(--surface);border:1px solid var(--line);border-radius:var(--r);padding:var(--p);overflow:auto;box-shadow:var(--elev)}
.L09 .sb{grid-area:sb;background:transparent;color:var(--muted)}.L09 .sb button{color:var(--muted)}.L09 .sb .persp button[aria-pressed=true]{background:var(--sel);color:var(--fg)}""",
    "L10": """.L10{display:grid;height:100vh;grid-template:auto 1fr auto/1fr;grid-template-areas:"top" "center" "sb"}
.L10 .top{grid-area:top}.L10 .center{grid-area:center;display:flex;flex-direction:column;min-height:0;padding:var(--p)}
.L10 .bento{display:grid;flex:1;min-height:0;gap:var(--p);grid-template:1.2fr 1fr .9fr/14em 1.4fr 1fr;grid-template-areas:"tr ed pl" "tr ed di" "tr ss dg"}
.L10 .c{display:flex;min-height:0;min-width:0}.L10 .c>.panel{flex:1}.L10 .tr{grid-area:tr}.L10 .ed{grid-area:ed}.L10 .pl{grid-area:pl}.L10 .di{grid-area:di}.L10 .ss{grid-area:ss}.L10 .dg{grid-area:dg}.L10 .sb{grid-area:sb}""",
}

# 小さい画面（390 px 幅）: 列を 1 本に積み、全体をスクロールさせる
SMALL_CSS = """@media (max-width:760px){body{overflow:auto}
.L01,.L02,.L03,.L04,.L05,.L06,.L07,.L08,.L09,.L10{display:flex!important;flex-direction:column;height:auto;min-height:100vh}
.side,.left,.right,.act,.rail,.menubar,.sheet,.tb{max-height:16em;overflow:auto;width:auto!important}
.act,.rail{flex-direction:row!important}.stage{min-height:22em}.mgrid,.bento,.split2,.plotview,.debugview,.dockbody{display:flex!important;flex-direction:column}
.sb{flex-wrap:wrap;white-space:normal}.top{flex-wrap:wrap}.L09 .center{flex-direction:column;padding:0 var(--p)}}"""

JS = """(()=>{const r=document.documentElement,q=new URLSearchParams(location.search);
const h=new URLSearchParams(location.hash.slice(1)),t=q.get('theme')||h.get('theme');if(t==='light'||t==='dark')r.dataset.theme=t;
addEventListener('message',e=>{const d=e.data;if(d&&d.type==='gm-theme'&&(d.theme==='light'||d.theme==='dark'))r.dataset.theme=d.theme});
const p=q.get('persp');if(p)setP(p);
function setP(k){document.body.dataset.persp=k;document.querySelectorAll('[data-persp-btn]').forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.perspBtn===k)))}
document.querySelectorAll('[data-persp-btn]').forEach(b=>b.addEventListener('click',()=>setP(b.dataset.perspBtn)));
document.querySelectorAll('[data-theme-toggle]').forEach(b=>b.addEventListener('click',()=>{const d=r.dataset.theme?r.dataset.theme==='dark':matchMedia('(prefers-color-scheme: dark)').matches;r.dataset.theme=d?'light':'dark'}));
document.querySelectorAll('[role=tablist]').forEach(l=>l.addEventListener('click',e=>{const b=e.target.closest('[role=tab]');if(!b)return;l.querySelectorAll('[role=tab]').forEach(x=>x.setAttribute('aria-selected',String(x===b)))}));})();"""


def vars_css(t: dict) -> str:
    return ";".join(f"--{k}:{v}" for k, v in t.items())


def style_css(st: dict) -> str:
    common = (f"--font-ui:{st['font-ui']};--font-head:{st.get('font-head', st['font-ui'])};--font-code:{st['font-code']};"
              f"--fs:{st['fs']}px;--p:{st['pad']}px;--r:{st['radius']}px;--bw1:{st['bw']}px;--bw0:{max(st['bw'], 1) if st['bw'] else 0}px;"
              f"--elev:{st['shadow']};--shadow:{st['shadow']};--case:{st['case']};--kw-w:{st['kw-w']}")
    return (f":root{{color-scheme:light;{common};{vars_css(st['light'])}}}"
            f"@media (prefers-color-scheme:dark){{:root:not([data-theme=light]){{color-scheme:dark;{vars_css(st['dark'])}}}}}"
            f":root[data-theme=dark]{{color-scheme:dark;{vars_css(st['dark'])}}}")


def page(vid: str, lid: str, st: dict) -> tuple[str, dict]:
    lname, fn, ladv, ldesc = LAYOUTS[lid]
    meta = {"id": vid, "layout": lid, "layout_name": lname, "style": st["id"], "style_name": st["name"], "family": st["family"],
            "density": "compact" if st["pad"] <= 4 else ("comfortable" if st["pad"] >= 8 else "regular"),
            "font_ui": st["font-ui"].split(",")[0].strip("'"), "advice": sorted(set(ladv + st["advice"])),
            "layout_note": ldesc, "style_note": st["note"]}
    meta["tools"] = sorted({TOOLS[a.split("-")[0]] for a in meta["advice"]})
    css = (style_css(st) + BASE_CSS.replace("%BUTTON%", BUTTONS[st["button"]]) + PATTERN[st["pattern"]] + LAYOUT_CSS[lid] + SMALL_CSS)
    title = f"{vid} {lname} × {st['name']}"
    doc = (f'<!doctype html>\n<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
           f"<title>{html.escape(title)}</title><style>{css}</style>"
           f'<script type="application/json" id="meta">{json.dumps(meta, ensure_ascii=False)}</script></head>'
           f'<body data-persp="model">{fn()}<script>{JS}</script></body></html>\n')
    return doc, meta


def index(metas: list[dict]) -> str:
    secs = []
    for lid, (lname, _, _, ldesc) in LAYOUTS.items():
        cards = "".join(
            f'<li><a href="{m["id"]}.html"><span class="thumb"><iframe src="{m["id"]}.html" loading="lazy" tabindex="-1" title="{m["id"]} の縮小表示"></iframe></span>'
            f'<b>{m["id"]}</b> {html.escape(m["style_name"])}</a> <a class="dk" href="{m["id"]}.html#theme=dark">暗</a></li>'
            for m in metas if m["layout"] == lid)
        secs.append(f'<section><h2 id="{lid}">{lid} {lname}</h2><p>{ldesc}</p><ul class="grid">{cards}</ul></section>')
    nav = " ".join(f'<a href="#{lid}">{lid}</a>' for lid in LAYOUTS)
    css = (":root{color-scheme:light dark;--bg:#fff;--fg:#1b1b1b;--muted:#555;--line:#ddd;--accent:#0b5cad}"
           "@media (prefers-color-scheme:dark){:root{--bg:#0d1117;--fg:#e6edf3;--muted:#9aa7b4;--line:#30363d;--accent:#58a6ff}}"
           "body{margin:0;padding:16px;background:var(--bg);color:var(--fg);font:14px/1.5 system-ui,sans-serif}a{color:var(--accent)}"
           ".grid{list-style:none;padding:0;display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:12px}"
           ".thumb{display:block;width:240px;height:150px;overflow:hidden;border:1px solid var(--line);border-radius:6px;margin-bottom:4px}"
           ".thumb iframe{width:1440px;height:900px;border:0;transform:scale(.1667);transform-origin:0 0;pointer-events:none}"
           "p{color:var(--muted)}.dk{font-size:.85em}")
    return (f'<!doctype html>\n<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
            f"<title>GlobeMode UI 案の一覧</title><style>{css}</style></head><body><h1>GlobeMode の UI 案（{len(metas)} 案）</h1>"
            f'<p>配置 10 種 × スタイル 10 種（S387）。採点は <a href="../scoring.md">scoring.md</a>、各案のメタデータは <a href="variants.json">variants.json</a>。'
            f"右下の明暗のボタンと、パースペクティブ（ようこそ・モデリング・プロット・デバッグ）の切り替えは各案で動く。</p><nav>{nav}</nav>{''.join(secs)}</body></html>\n")


SCORING_HEAD = """# UI 案の採点表（S387）

案は [variants/index.html](variants/index.html)（一覧）にある。各案は 1 つの HTML で、右下（L08 は上）のボタンで明暗とパースペクティブを切り替えられる。
採点の画面（S389 の `src/Astro/review`）もこの表の形で読み書きする。列の順と見出しは変えない。

## 進め方（2 段）

1. **まず配置を 3 つ選ぶ。** 各配置の節の 1 行目（スタイル S03＝今の配色の延長）だけを開き、配置 10 種を見比べて、残す 3 つの節の見出しの下の「選ぶ: □」を「選ぶ: ■」に書き換える。
2. **選んだ 3 つの配置の中で、スタイル 10 種を採点する。** 各軸 1〜5 点（整数）。空欄は未採点として扱う。合計は空欄でよい（rank.py が計算する）。
3. `python3 -I doc/design/tools/rank.py` で順位を出す（軸の重みは `--weight 軸の id=2` で変えられる）。

## 評価の軸

| 軸 | id | 1〜5 点の基準 |
| --- | --- | --- |
%AXES%

## 採点
"""


def scoring(metas: list[dict]) -> str:
    """scoring.md の全体。1 行 = 1 案。列は | id | 配置 | スタイル | 軸… | 合計 | メモ |"""
    axes = "\n".join(f"| {n} | `{a}` | {c} |" for a, n, c in AXES)
    out = [SCORING_HEAD.replace("%AXES%", axes)]
    head = "| id | 配置 | スタイル | " + " | ".join(n for _, n, _ in AXES) + " | 合計 | メモ |"
    sep = "| --- " * (len(AXES) + 5) + "|"
    for lid, (lname, _, _, ldesc) in LAYOUTS.items():
        out += [f"### {lid} {lname}", "", f"{ldesc}。", "", "選ぶ: □", "", head, sep]
        out += [f"| {m['id']} | {lid} {lname} | {m['style']} {m['style_name']} |" + "  |" * (len(AXES) + 2) for m in metas if m["layout"] == lid]
        out.append("")
    return "\n".join(out)


def manifest(metas: list[dict]) -> dict:
    return {
        "axes": [{"id": a, "name": n, "criteria": c} for a, n, c in AXES],
        "layouts": [{"id": k, "name": v[0], "note": v[3]} for k, v in LAYOUTS.items()],
        "styles": [{"id": st["id"], "name": st["name"], "family": st["family"], "note": st["note"]} for st in TOKENS],
        "variants": [{"id": m["id"], "layout": m["layout"], "style": m["style"], "file": f"{m['id']}.html",
                      "title": f"{m['id']} {m['layout_name']} × {m['style_name']}", "tools": m["tools"], "advice": m["advice"]} for m in metas],
    }


def main(argv: list[str]) -> int:
    only = argv[argv.index("--only") + 1] if "--only" in argv else None
    errs = [e for st in TOKENS for e in check_style(st)]
    for e in errs:
        print("NG", e)
    OUT.mkdir(parents=True, exist_ok=True)
    metas = []
    n = 0
    for li, lid in enumerate(LAYOUTS):
        for si, st in enumerate(TOKENS):
            vid = f"V{li * 10 + si + 1:03d}"
            doc, meta = page(vid, lid, st)
            metas.append(meta)
            if only and lid != only:
                continue
            (OUT / f"{vid}.html").write_text(doc, encoding="utf-8")
            n += 1
    if not only:
        (OUT / "variants.json").write_text(json.dumps(metas, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        (OUT / "index.html").write_text(index(metas), encoding="utf-8")
        (OUT / "manifest.json").write_text(json.dumps(manifest(metas), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    if "--scoring" in argv:
        sc = DESIGN / "scoring.md"
        if sc.exists():
            print("scoring.md は既にある（採点を消さないため書かない）")
        else:
            sc.write_text(scoring(metas), encoding="utf-8")
    print(f"{n} 案を書いた。コントラストの NG {len(errs)} 件")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
