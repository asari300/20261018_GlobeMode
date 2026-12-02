# S387 `ui-design-variants`

| | |
| --- | --- |
| 日付 | 2026-12-02 |
| ブランチ | `feature/s387-ui-design-variants` |
| worktree | `.git-worktree/s387-ui-design-variants` |
| Phase | P7 |
| セッション文書 | `doc/sessions/S387-ui-design-variants/` |
| セッション記録 | `log/sessions/2026-11-02-a2580a13-3889-4662-9db4-a45dc1ca6772.md` |

## 依頼

UI デザインの品質を上げる。Rumoca playground と OMEdit を参考に配置と必要最小限の要素を決め、デザインのスキル・MCP を使って約 100 種の見た目を作る。評価の軸と採点用の表（ユーザーが採点）を作り、採点のあとで各アプリへ反映できるように準備する。フレームワークのアイコンを右下に置き、全案に明暗の切り替えを付ける。アプリのコード（`src/`）は変えない。途中でコーディネーターから、S389 の採点の画面のための約束（`variants/manifest.json`、`?theme=`・`#theme=`・`postMessage` での明暗、`scoring.md` の列の形）が届いた。

## 決めたこと

- 100 案 = 配置 10 種（別々の DOM）× スタイル 10 種（tokens.json）。生成は `doc/design/tools/gen.py`（標準ライブラリだけ）。id は（配置 − 1）× 10 ＋ スタイル。
- 色の名前は `theme.css` の変数名に合わせた。足したのは `surface`・`surface2`・`accent-fg`・`ok`・`code-bg`・`sb-bg`・`sb-fg`・`plot1`〜`plot3`。
- コントラストは文字 4.5・プロットの線 3 を全案・明暗で検査する。最初は S05 の暗で 2 組（`accent`・`ok` と `surface2`）が落ちたので、`surface2` を `#434c5e` から `#3e4658` に直した。
- 外部の道具は scratchpad に clone して読むだけにした。実行したのは ui-ux-pro-max の `search.py` だけ（中身を読み、ローカルの CSV と標準ライブラリだけと確かめた）。figma-mcp-go は GitHub が 451 を返し、clone できなかった。Taste Skill は Stop フックで `gate.mjs` を自動で動かす。Chrome DevTools MCP は既定で利用統計を送る。どちらも入れない理由として research に書いた。
- 採点は 2 段（配置を 3 つ選ぶ → スタイルを採点）。`scoring.md` は `gen.py --scoring` で、ファイルが無いときだけ書く（採点を消さない）。
- 今の UI の撮影は `web.yml` の artifact `globe-web`（run 43870083855）を COOP・COEP 付きで配って撮った。JPEG の画質 35 で各 100 KB 未満。
- `uv sync` は maturin のビルドを避けるため `--no-install-project` にした（Playwright だけが要る）。

## やったこと

- `doc/design/README.md`: 棚卸し・必要最小限の要素の表・今の UI の写真（明・暗）。
- `doc/design/variants/`: V001〜V100.html、`index.html`（縮小の iframe の一覧）、`variants.json`、`manifest.json`。
- `doc/design/scoring.md`: 軸 10 本と 100 行の表。
- `doc/design/apply.md`: トークンの対応表、アプリごとの手順、App.svelte の分割の見積もり。
- `doc/design/tools/`: `gen.py`・`tokens.json`・`rank.py`・`export_css.py`・`shoot.py`・`shoot_current.py`。
- `doc/research/ui-design-tools-2026-12-02.md`: 道具 15 種と足した 3 種（Style Dictionary・Terrazzo・culori）、商標の扱い、助言の札。
- セッション文書、索引、roadmap の 1 行、CHANGELOG の Unreleased。

## 検証

- コードの検査（fmt / clippy / test / deny）: Rust を触っていないので回していない。
- `gen.py`: 100 案、コントラストの NG 0 件。
- `rank.py --test`・`export_css.py --test`: どちらも self-test ok。
- `shoot.py --mobile`: 100 案 × 明・暗・390 px で、コンソールの誤り 0 件、横のはみ出し 0 件。10 案（S03 × 配置 10）と、スタイルの見本 12 枚、パースペクティブ 3 面を目で見て、プロットと図の大きさ（L05・L10）、プロットの面の高さを直した。
- `check_docs.py`: S387 のデッキ OK / 文書 1507 件・相対リンク 6077 件で切れ 0 件（一覧の暗のリンクは `?theme=dark` だと検査がファイル名と見なすので `#theme=dark` にした）。
- `render_slides.py`（S387 のデッキ、load 18 のとき）: 9 枚 × 3 表示で問題 0 件。目でも見た。
- 明暗の約束: `#theme=dark` で暗、`postMessage({type:"gm-theme",theme:"light"})` で明、ボタンで暗、パースペクティブのボタンで `plot` になることを Playwright で確かめた。
- セッション記録の `--check`: 取りこぼし 0 件。
- `doc/design/` の大きさ 3.6 MB（JPEG は 2 枚、各 100 KB 未満）。

## 残したこと

- 採点はユーザー（S389 の採点の画面でもよい）。
- 各アプリへの反映（apply.md）とフレームワークのアイコンの実装（S388）。
- Figma 系の MCP は試していない（アカウントとデスクトップアプリが要る）。
- Rumoca playground と OMEdit の画面は、依頼の文の説明に基づく。今回は撮っていない。
