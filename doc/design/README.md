# UI デザインの案と棚卸し（S387）

GlobeMode の UI の見た目を上げるための材料をまとめた。中身は 4 つある。

| 文書 | 中身 |
| --- | --- |
| この README | 今の Svelte の UI にある要素の棚卸しと、Rumoca playground・OMEdit と比べた「必要最小限の要素」 |
| [variants/index.html](variants/index.html) | 案 100 種（配置 10 × スタイル 10）の一覧。1 案が 1 つの静的 HTML |
| [scoring.md](scoring.md) | 評価の軸 10 本と採点表。ユーザーが手で埋める |
| [apply.md](apply.md) | 選んだ案を各アプリ（Svelte・Leptos・Dioxus・整形のウェブアプリ 8 実装・VS Code）へ写す手順 |

道具の調査は [research/ui-design-tools-2026-12-02.md](../research/ui-design-tools-2026-12-02.md) にある。アプリのコード（`src/`）は変えていない。

## 1. 今の UI（2026-12-02、main `459360c7`）

ブラウザ版の配布物（`web.yml` の artifact `globe-web`、run 43870083855）を静的に配信して、MSL を読み、`Decay` を実行したあとに撮った（[tools/shoot_current.py](tools/shoot_current.py)、1440×900 の全ページ）。

| 明 | 暗 |
| --- | --- |
| ![今の UI（明）](current/current-light.jpg) | ![今の UI（暗）](current/current-dark.jpg) |

見て分かること:

- 上の帯にボタンと選択が 20 個ほど折り返して並び、主な操作（検査・実行）が埋もれている。
- 「はじめに」「実行の設定」「MSL の状態」の文が、エディタより上に積まれる。エディタは画面の中ほどから始まり、高さは 16rem に固定されている。
- 結果（診断・プロット・BLT・段・線形化・グラフ）はページの下に縦に足されていくので、スクロールしないと見えない。
- 明暗は `theme.css` の変数で切り替わり、色の品質は保たれている。今回の課題は色よりも、配置と要素の数にある。

## 2. 要素の棚卸し（`src/Svelte/src/App.svelte` と `lib/`）

| 区分 | 要素 | 今の置き場所 | 部品 |
| --- | --- | --- | --- |
| ファイル | 開く・最近使ったファイル・保存・名前を付けて保存 | 上の帯 | App.svelte |
| ファイル | 開いているファイルのタブ（並べ替え・閉じる・未保存の印） | エディタの上 | App.svelte |
| ライブラリ | MSL の版の選択・取得（Desktop）、MSL を読む（ブラウザ）、更新を確認 | 上の帯 | App.svelte |
| ライブラリ | ライブラリの木（検索、開く、図へ足す） | エディタの左（MSL を読んだときだけ） | LibraryTree・TreeIcon・SvgTree |
| 編集 | エディタ（CodeMirror、補完・リネーム・参照・整形） | 中央 | editor.ts |
| 編集 | リネームの入力・元に戻す、参照の表 | エディタの下 | App.svelte |
| 編集 | モデル名の欄、ファイルのモデルの選択 | 上の帯 | App.svelte |
| 表示 | 説明・図・アイコン（図の部品の移動・結線・途中の点・削除） | エディタの右 | DocsPanel・DiagramView・IconView・diagram-*.ts |
| 表示 | パラメータのダイアログ | 図から | ParameterDialog |
| 検査 | 検査のボタン、検査のフロントエンド（設定・Rumoca・自前） | 上の帯 | App.svelte |
| 検査 | 診断の表（コード・段・重さ・内容、未対応の要約） | ページの下 | App.svelte |
| 実行 | 実行・止める、強行（それでも実行する） | 上の帯・進捗の行 | App.svelte |
| 実行 | 実行の設定（ソルバ 1 つか複数、開始・終了・許容誤差・最大積分次数・出力の間隔・刻み幅・予算、パラメータの上書き） | エディタの上 | SimSettings |
| 結果 | プロット（信号の選択・右軸・CSV と PNG の書き出し）、最後の時刻の値 | ページの下 | plot/Plot・results.ts |
| 結果 | 複数ソルバの比較 | ページの下 | ManyResult |
| 結果 | 結果のファイルを開いたときのパラメータの表 | タブの下 | App.svelte |
| 解析 | グラフ（connect のグラフ） | ページの下 | graph/Graph |
| 解析 | BLT・段（flat → DAE → インデックス → BLT → tearing）・線形化（A・B・C・D と固有値） | ページの下 | BltPanel・StagesPanel・LinearizeView |
| FMI | FMU を書き出す（FMI の版、P5a / P5b、注記）、FMU を開く、SSP の協調シミュレーション | 上の帯・フォーム | FmuForm・CosimForm |
| その他 | 明暗の選択、はじめに、設定を読み直す（Desktop）、別ウィンドウの警告、保存の通知、スキップリンク | 上の帯・各所 | App.svelte・theme.svelte.ts |

## 3. 必要最小限の要素（Rumoca playground・OMEdit と比べて）

Rumoca playground（<https://cognipilot.github.io/rumoca/>）と OMEdit の画面の構成は、依頼の文にある説明に基づく（2026-12-02 時点。画面は直接は撮っていない）。

| 要素 | Rumoca | OMEdit | 今の GlobeMode | 判断 | 案での置き場所 |
| --- | --- | --- | --- | --- | --- |
| ライブラリの木 | EXPLORER | ライブラリの木（Filter Classes） | MSL を読んだときだけ左に出る | **残す**。いつも出し、絞り込みを木の上に置く | 左の側の帯（L01〜L06）、パンくず（L07） |
| アウトライン・要素 | OUTLINE | Elements | 無い | **足す**（小さく） | 木の下（L01・L02・L03） |
| タブつきのエディタ | 中央 | テキストのビュー | ある（高さが固定） | **残す**。高さを画面に合わせる | 中央 |
| 図・アイコン・説明 | 無い | 図・アイコン・説明のビュー | エディタの右 | **残す**。図とテキストを同じ場所のタブか分割に | 中央の分割（L02・L08）、右の帯（L06） |
| 診断 | ERRORS | メッセージ（すべて・通知・警告・誤り） | ページの下 | **残す**。下の領域へ。種類で絞れるタブに | 下（L01・L02・L03・L05） |
| 主な操作（検査・実行） | 右上 | ツールバー | 20 個の中に埋もれる | **残す**。目立たせ、ほかと分ける | 右上の主ボタン（L01・L09）、ツールバーの先頭 |
| 二次の操作（グラフ・BLT・段・線形化・整形・FMU） | 無い | メニュー・ツールバー | 上の帯 | **畳む**。アイコンのツールバーかメニュー、コマンドパレット | アイコン（L06・L07・L08）、パレット（L09） |
| 実行の設定 | 無い | シミュレーションの設定のダイアログ | エディタの上に常に開く | **畳む**。開始・終了・許容誤差・ソルバの 4 つだけ見せる | 右の帯・下のドック |
| プロット | 無い | プロットのパースペクティブ | ページの下 | **残す**。下のドックかプロットの面へ | 下・右・プロットの面 |
| BLT・段・線形化・グラフ | 無い | Debugging のパースペクティブ | ページの下 | **畳む**。デバッグの面へ | デバッグの面 |
| パースペクティブの切り替え | 無い | 右下（ようこそ・モデリング・プロット・Debugging） | 無い | **足す** | 状態バーの右下（全案）、上の大きな切り替え（L08） |
| 状態の小さなバッジ | Runtime: Ready・Compile | 無い | 進捗の文 | **足す**。実行時・検査の状態を状態バーに | 状態バーの左 |
| プロジェクトの操作（新規・例・フォルダを開く） | PROJECT | ファイルのメニュー | 開く・最近 | **残す**。例は「ようこそ」の面に | 左上（L01）、ようこその面 |
| 明暗の選択 | THEME（System） | 無い | 上の帯の選択 | **残す**。状態バーの小さなボタンに | 状態バーの右端 |
| はじめに | 無い | Welcome | エディタの上に出る | **畳む**。ようこその面へ | ようこその面 |
| フレームワークのアイコン | 無い | 無い | 無い | **足す**（S388 で実装） | 状態バーの右下（Svelte・Tauri・wasm） |
| Assistant | 右上 | 無い | 無い | 足さない（今回の範囲の外） | — |

## 4. 案の作り方

- 配置 10 種 × スタイル 10 種 = 100 案。id は `V001`〜`V100`。番号は「（配置の番号 − 1）× 10 ＋ スタイルの番号」（例 V023 = L03 VS Code 型 × S03 中立）。
- 配置はそれぞれ別の DOM の組み立て（`tools/gen.py` の `L01()`〜`L10()`）を持つ。色を流し込んだだけの水増しにはしていない。
- スタイルは [tools/tokens.json](tools/tokens.json) の明・暗のトークン（色 26 個）と、書体・文字の大きさ・間隔・角丸・枠の太さ・影・見出しの大文字化・ボタンの形・背景の模様。色の名前は `src/Svelte/src/theme.css` の変数と同じにした。
- 全案に共通: 明暗の切り替え（右下のボタン、`?theme=light|dark`、`#theme=dark`、親からの `postMessage({type:"gm-theme", theme})`）、パースペクティブの切り替え（ようこそ・モデリング・プロット・デバッグで中央の面が変わる。`?persp=plot` でも開ける）、状態バーの右下のフレームワークのアイコン（自作の SVG）。
- 外部の CDN・フォント・画像を読まない。書体は OS に入っているものを名前で並べ、無ければ system-ui と ui-monospace に落ちる。
- 文字のコントラスト比（WCAG 2.x）は、明・暗の両方で、文字 4.5 以上・プロットの線 3 以上を `gen.py` が全組で検査する（2026-12-02 で 0 件の NG）。
- 全案を 1440×900 の明・暗と 390×844 で開き、コンソールの誤りと横のはみ出しが 0 件であることを [tools/shoot.py](tools/shoot.py) で確かめた。撮影は `log/local/design/`（コミットしない）。

### 再生成

```bash
python3 -I doc/design/tools/gen.py                     # 100 案・variants.json・manifest.json・index.html
python3 -I doc/design/tools/gen.py --scoring           # scoring.md が無いときだけ書く（採点を消さない）
uv run --no-sync python doc/design/tools/shoot.py --mobile   # 撮影と検査
python3 -I doc/design/tools/rank.py                    # 採点の順位
```

### 採点の画面（S389）との約束

[variants/manifest.json](variants/manifest.json) が `axes`（評価の軸）・`layouts`・`styles`・`variants`（id・layout・style・file・title・tools）を持つ。パスは manifest.json からの相対。`scoring.md` の表は 1 行 1 案で、列は `| id | 配置 | スタイル | <軸の name を manifest の順に> | 合計 | メモ |`。
