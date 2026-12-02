# mos（OpenModelica のスクリプト）での自動化の検討（S385）

- 確認日: 2026-11-26
- 目的: レビューと監査のたびに手で書いている omc との突き合わせを、`.mos` で自動化できるかを確かめる。ここでは検討だけで、実装はしていない。
- 手元の環境: `omc --version` は `OpenModelica 1.27.2`（`/usr/bin/omc`）。`globe` は S383 の debug ビルド（`globe 0.2.0`）。
- 関数の説明の出典: OpenModelica User's Guide の Scripting API <https://openmodelica.org/doc/OpenModelicaUsersGuide/latest/scripting_api.html>（[openmodelica-dymola.md](openmodelica-dymola.md) の S008 の節と同じ出典。今回は URL を開き直していない。下の表は手元の omc で動かした結果）。
- ライセンス: omc は別プロセスで呼ぶだけにする（[CLAUDE.md](../../CLAUDE.md) の 3、[ADR-0010](../adr/0010-omc-comparison.md)）。

## 1. いま `.mos` を使っている所

| 場所 | 何をするか | コミット済みか |
| --- | --- | --- |
| `cargo xtask omc-compare`（`src/Rust/xtask/src/omc.rs`、`mise run msl:omc`） | MSL の例題 566 本を 50 本ごとに 1 つの `.mos` にし、`checkModel` と `translateModel` の結果を印（`@@BEGIN`・`@@ERR`・`@@TRANSLATE`・`@@END`）で切って `globe check` と比べる。報告は [doc/omc-compare.md](../omc-compare.md) | 済み。手元で回す（CI には無い） |
| レビュー 9〜11 回目の `dd.py`・`cmp.sh`（`.git-worktree/target-shared/review11/repro/`） | 1 本の `.mo` を `instantiateModel` に掛け、変数ごとのスカラーの数を自前の flat（`flatprobe` という別のバイナリ）と比べる | **未コミット**。レビューのたびに作り直している（[11 回目の記録](../../log/review/2026-11-16-s376-s377-review11.md) の結論の末尾） |

`omc.rs` の `script()` は `setModelicaPath(<data/msl>)` と `loadModel(Modelica, {"4.1.0"})` を固定で書く。MSL 以外のパッケージ（`src/Modelica/GlobeModeValidation`、`data/libs/*`）は対象にできない。

## 2. 手元で確かめたこと（omc 1.27.2）

| 項目 | 結果 |
| --- | --- |
| `loadFile("M.mo")` → `instantiateModel(M)` | フラットなモデルの文字列を返す。変数は 1 行ずつ（`Real x.b[1](start = 0.0);`）。`extends P(n = 5)` を通した `P5.X x` の `b[n + 1]` は 6 本 |
| `checkModel(M)` | `Class M has 6 equation(s) and 6 variable(s).` |
| `simulate(M, stopTime=1.0, numberOfIntervals=10, outputFormat="csv")` | `M_res.csv` をカレントディレクトリに書く。`timeTotal` 3.52 s のうち `timeCompile` が 3.40 s（C のコンパイル）。生成物は 20 個以上 |
| `getClassNames(P, recursive=true, qualified=true)`・`getClassRestriction(C)`・`isPartial(C)` | パッケージの中のクラスを列挙し、`model` で `partial` でないものを選べる |
| `uses` 注釈のあるパッケージを `loadFile` | omc 同梱の `Modelica 4.1.0` を自動で読む。`data/msl` の素の 4.1.0 と比べるなら、ADR-0010 のとおり先に `setModelicaPath` と `loadModel` を書く |

## 3. 試しに回した結果（GlobeModeValidation）

スクラッチの 30 行の Python で、`GlobeModeValidation` の `partial` でない `model` 74 本を、omc の `checkModel` の数と `globe check --frontend native --json` の `balance` で比べた。

| 項目 | 値 |
| --- | --- |
| 対象 | 74 本（クラスは 111 個） |
| 方程式数・変数数が同じ | 69 本 |
| omc の所要 | 3.9 s（1 プロセス、111 クラスの `checkModel`） |
| `globe` の所要 | 502.8 s（debug ビルド、1 本 1 プロセス。毎回 `data/msl` を読む） |

数が違った 5 本は、どれも自前の段の誤りではなかった。

| モデル | omc | globe（native） | 理由 |
| --- | --- | --- | --- |
| `Simulation.InputDecay` | 3 / 3 | 2 / 2 | omc は最上位の `input` を方程式 1・変数 1 として数える |
| `Simulation.EnumString` | 3 / 3 | 2 / 2 | 同上 |
| `Simulation.LinearSystem` | 6 / 6 | 5 / 5 | 同上 |
| `Init.OuterModification.Volume` | 2 / 2 | 判定なし | native が S4 で未対応として止まる（既知） |
| `Invalid.SignalTypeMismatch` | 失敗（connect の型の誤り） | 3 / 3、S6 で NG | どちらも NG。止まる段が違う |

数え方の違い（最上位の `input`）があるので、比べるのは ADR-0010 と同じ「合う / 合わない」にする。

もう 1 つ分かったこと: 共有の target の `release/globe`（2026-11-16 07:44 のビルド、S378 の前）で同じ例を回すと、`P5.X x` の変数が 6 でなく 2 になった。最新の debug ビルドでは 6 で、古いバイナリが原因だった。自動化するなら、比べる前に必ずビルドする（`cargo run` で呼ぶ）。

## 4. 案

| 案 | 中身 | 大きさ | 見つかるもの |
| --- | --- | --- | --- |
| A | `omc-compare` に `--library <dir> --package <根>` を足す（`msl-funnel` と `diff-frontend` には S058・S369 からある）。`script()` の `loadModel(Modelica, …)` をパッケージ名に変えるだけ | 小 | `GlobeModeValidation` と公開ライブラリでの S5・S6 の食い違い |
| B | レビューの `dd.py` を xtask に入れる（`cargo xtask omc-flat <dir>`）。`instantiateModel` の変数ごとの数を自前の flat と比べる。再現の `.mo` を `globe-mode-flat/tests/data/` に置けば、次のレビューの回帰になる | 中。自前の flat の変数の一覧を出す口が要る（いまは repo の外の `flatprobe`） | 定数・`redeclare` の経路の誤り（11 回目の 9 件の型） |
| C | `simulate(…, outputFormat="csv")` の結果を `globe simulate` と管で比べる。参照結果の無い `GlobeModeValidation.Simulation` 向け | 中。1 本 3.4 s のコンパイル、生成物の掃除 | 数値の食い違い |
| D | `globe` が `.mos` を読む（`loadFile`・`checkModel`・`simulate` の部分集合） | 大 | なし（利用者向けの機能。`globe check`・`simulate` の `--json` で同じことができる） |

## 5. 勧め

- **A を先に、次に B。** A は既存の印と再実行の仕組みをそのまま使え、足すのは引数 2 つ。B は 11 回目のレビューが「毎回 `flatprobe` の別名を作る手間がかかる」と書いた所を無くす。
- C は MSL に MAP-LIB の参照結果があるので急がない。D は作らない。
- CI には入れない（ADR-0010 のまま）。ランナーに omc を入れる時間は【未確認】。入れるなら手動の workflow にする。
- 今回の監査（S385）の指摘は、ほとんどが「壊れた入力で止まらない・落ちる」型で、omc との突き合わせでは見つからない。mos の自動化が効くのは「値や数が omc と違う」型（レビュー 5〜11 回目の指摘）に限る。
