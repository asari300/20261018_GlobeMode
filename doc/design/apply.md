# 選んだ案を各アプリへ写す準備（S387）

[scoring.md](scoring.md) の採点で案が決まったあとに、その案のトークン（色・間隔・書体・角丸・影）と配置を、各アプリへ写す手順。
S387 ではアプリのコード（`src/`）を変えていない。ここに書くのは対応表・手順・見積もりだけ。

## 1. 流れ

```mermaid
flowchart LR
  T[tools/tokens.json] -->|gen.py| V[variants/*.html]
  V -->|採点| S[scoring.md]
  S -->|rank.py| R[選んだ案 Vnnn = Lxx × Syy]
  R -->|export_css.py Syy svelte| A[src/Svelte/src/theme.css]
  R -->|export_css.py Syy leptos| B[Leptos・Dioxus の style.css]
  R -->|export_css.py Syy fmt| C[整形のウェブアプリ 8 実装]
  R -->|export_css.py Syy vscode| D[VS Code のパネル panel.js]
  R -->|Lxx| E[App.svelte の分割]
```

1. `python3 -I doc/design/tools/rank.py` で上位を出し、ユーザーが 1 案（配置 Lxx とスタイル Syy）を決める。配置とスタイルを別の案から選んでもよい（例: 配置は L03、色は S01）。
2. 色だけ変えるなら 2 章、配置も変えるなら 4 章へ進む。
3. 写したあとの検査は 5 章。

## 2. トークンの対応表

トークンの名前は `src/Svelte/src/theme.css` の変数名に合わせてある。「—」はそのアプリに出さない。

| トークン | 役割 | Svelte `theme.css` | Leptos・Dioxus `style.css` | 整形のウェブアプリ（提案） | VS Code のパネル | shadcn の慣例（参考） |
| --- | --- | --- | --- | --- | --- | --- |
| `bg` | 地 | `--bg`（今もある） | `--bg` | `--bg` | `--gm-bg` ← `--vscode-editor-background` | `--background` |
| `surface` | 面（パネル） | `--surface`（足す） | — | — | `--gm-diagram-bg` | `--card` |
| `surface2` | 2 段目の面（帯・見出し） | `--surface2`（足す） | `--panel` | — | — | `--muted` |
| `fg` | 本文 | `--fg` | `--fg` | `--fg` | `--gm-fg` ← `--vscode-editor-foreground` | `--foreground` |
| `muted` | 補足の文字 | `--muted` | `--muted` | `--muted` | — | `--muted-foreground` |
| `border` | 入力の枠 | `--border` | — | — | — | `--input` |
| `line` | 区切りの線 | `--line` | `--line` | `--line` | `--gm-line` ← `--vscode-panel-border` | `--border` |
| `hover`・`sel` | 指した行・選んだ行 | `--hover`・`--sel` | — | — | — | `--accent` |
| `accent`・`accent-fg` | 主ボタン・リンク・フォーカス | `--accent`・`--accent-fg`（足す） | `--accent` | `--accent`・`--accent-fg` | `--gm-accent` ← `--vscode-focusBorder` | `--primary`・`--primary-foreground`・`--ring` |
| `ok`・`warn`・`err`・`unsup` | 状態 | `--ok`（足す）・`--warn`・`--err`・`--unsup` | `--err` | `--err` | — | `--destructive` |
| `code-bg`・`syn-*` | エディタ | `--code-bg`（足す）・`--syn-kw` ほか 5 つ | — | `--code-bg` | — | — |
| `sb-bg`・`sb-fg` | 状態バー | `--sb-bg`・`--sb-fg`（足す） | — | — | — | — |
| `plot1`〜`plot3` | プロットの系列 | `--plot1`〜`--plot3`（足す。今は plot/Plot の中の固定の色） | — | — | — | `--chart-1`〜 |
| `font-ui`・`font-code`・`fs` | 書体と大きさ | `--font-ui`・`--font-code`・`--fs`（足す。App.svelte の `main { font: 14px/1.4 system-ui }` を置き換える） | — | — | VS Code の設定に従う | — |
| `pad`・`radius`・`shadow` | 間隔・角丸・影 | `--p`・`--r`・`--elev`（足す） | — | — | — | `--radius` |

明暗の塊は 3 つ（明の `:root`、OS が暗で手動の明でないとき、手動の暗 `[data-theme="dark"]`）。今の theme.css と Leptos・Dioxus の style.css と同じ形なので、`theme.svelte.ts` の切り替えはそのまま使える。

## 3. アプリごとの手順（色だけ）

| アプリ | 手順 | 規模 |
| --- | --- | --- |
| Svelte（Desktop・Android・ブラウザ） | `python3 -I doc/design/tools/export_css.py Syy svelte` の出力で `theme.css` の 3 つの塊を置き換える。足した変数（`--surface` など）を使うように、`lib/` の部品の固定の色を変数に直す。Plot の系列は 8 色の固定（`plot/Plot.svelte` の `COLORS`）で、トークンは 3 色なので、残りの 5 色もトークンに足す。DiagramView・IconView の白い地（`#fff`）と選択の青（`#06c`）は、Modelica の図形の色が白地を前提にしているので、地は暗でも白のまま残し、選択の色だけ `--accent` に替える案を勧める | 0.5〜1 セッション |
| Leptos・Dioxus（試験版） | `export_css.py Syy leptos` の出力で 2 つの `style.css` の先頭 3 行を置き換える（変数は 7 つだけ） | 小 |
| 整形のウェブアプリ 8 実装（actix・axum・loco・rocket の `src/index.html`、Astro の `index.astro`、FastAPI の `static/index.html`、Phoenix の `priv/index.html`、Wisp の `page.gleam`） | S388 で 8 つとも `theme.css` と同じ名前の変数（`--bg`・`--fg`・`--muted`・`--border`・`--line`・`--hover`・`--accent`・`--err`）と明・暗・OS の切り替えを持つようにした（写しの場所は [web-apps.md](../web-apps.md) の 2.1）。採点のあとは、各画面の `S388: 配色の変数` の `<style>` の値を `export_css.py Syy fmt` の出力で置き換える。axum・actix・rocket の 3 つは同じ HTML なので 1 つ直して写す | 0.5 セッション |
| VS Code の拡張（`panel.js` の説明・図・アイコンのパネル） | 利用者の VS Code のテーマに従うのが先。`#icon, #diagram { background: #fff }` を `export_css.py Syy vscode` の `--gm-diagram-bg`（`--vscode-editor-background` を優先し、無ければトークン）に替える。エディタの色は VS Code の配色テーマ（`syntaxes/`）の仕事で、ここでは変えない | 小 |

`export_css.py` は今は標準出力に出すだけ（ファイルを書き換えない）。書体・間隔・角丸は Svelte にだけ出す。案が決まったら、出力先のファイルの決まった印（例 `/* tokens:begin */`〜`/* tokens:end */`）の間を書き換える形に広げる。トークンが増えたら Style Dictionary か Terrazzo（[調査](../research/ui-design-tools-2026-12-02.md)）に移す選択肢もある。その場合は /add-dependency の手順で入れる。

## 4. 配置を変えるときの App.svelte の分割の見積もり

今の `App.svelte` は 1220 行で、上の帯・通知・タブ・作業領域・結果を 1 つの `<main>` に縦に積んでいる。どの配置でも、まず次の 6 つに分ける。

| 新しい部品 | 中身（今の App.svelte から移すもの） | 行の目安 |
| --- | --- | --- |
| `Shell.svelte` | CSS grid の枠（配置ごとの `grid-template-areas`）と、パースペクティブの状態 | 新規 80〜150 |
| `TopBar.svelte` | 開く・保存・最近・主ボタン（検査・実行・止める）・二次の操作 | 移す 60・新規 40 |
| `SideBar.svelte` | `LibraryTree` と新しいアウトライン | 移す 10・新規 60（アウトライン） |
| `EditorArea.svelte` | タブ・エディタ・`DocsPanel`（図・説明）・リネーム・参照 | 移す 80 |
| `BottomPanel.svelte` | 診断・プロット・BLT・段・線形化・グラフ・複数ソルバの比較のタブ | 移す 40・新規 60（タブ） |
| `StatusBar.svelte` | 実行時と検査のバッジ・行と列・MSL の版・フレームワークのアイコン（S388。S398 で Svelte・WebAssembly は公式のロゴ。**案のモックの中のアイコンは自作のまま**で、写すときは `FrameworkBadge.svelte` の今の表示をそのまま移す）・パースペクティブ・明暗 | 新規 80 |

配置ごとの追加の費用（上の分割の後）:

| 配置 | 追加で要るもの | 規模 |
| --- | --- | --- |
| L01 Rumoca 型・L03 VS Code 型・L05 下ドック | 分割だけでほぼ届く。L03 はアクティビティバー、L05 は畳んだ帯 | 小（分割と合わせて 2 セッション） |
| L02 OMEdit 型 | メニューバー（ファイル・編集・表示・シミュレーション・FMI・ツール・ヘルプ）と右の帯 | 中（+1 セッション） |
| L04 3 ペイン・L06 右ドック | 右の帯（折りたたみ）。SimSettings を細い幅でも崩れないように | 中 |
| L07 タブ中心 | プロット・BLT・図を「文書のタブ」として開く仕組み（タブの種類が増える） | 大（+2 セッション） |
| L08 パースペクティブ | 面ごとの並び（モデリング・プロット・デバッグ）と、面を移っても状態を保つこと | 中〜大 |
| L09 最小 | コマンドパレット（全操作とショートカットの一覧）と右から出る結果の 1 枚 | 中（パレットは他の配置にも使える） |
| L10 ベントー | カードの格子。小さい画面では縦に積む | 中 |

試験への影響: `src/Svelte/tests/test_ui.py` は `.library`・`.tabs`・`.welcome`・`table.diagnostics` などのセレクタを使っている（`table.diagnostics` は 14 か所）。分割しても、これらのクラスと ARIA の名前（「診断」「開いているファイル」など）を保てば、試験はほぼそのまま通る。スキップリンク（エディタへ・結果へ）とフォーカスの輪郭（S175・S179）は残す。

## 5. 写したあとの検査

1. コントラスト: `python3 -I doc/design/tools/gen.py` が tokens.json の全組を検査する（文字 4.5・プロットの線 3）。tokens.json を直したら回す。
2. Svelte の UI の試験: `src/Svelte` の `test_ui.py`（ブラウザ版）と、`ui-bench.yml` の測定（見た目で重くなっていないか）。
3. 明・暗・390 px 幅の撮影を目で見る（`shoot_current.py` を、新しいビルドの `dist/` に向けて回す）。
4. Android（`android.yml`）と VS Code（`vscode.yml`）は、該当のファイルを変えたときに回す。
