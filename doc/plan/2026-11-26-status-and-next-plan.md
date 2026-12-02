# 現状のまとめと今後の実装プラン（2026-11-26、S385）

- 書いた日: 2026-11-26。main `86013355`（S383 まで）と、S385 の監査の結果を見て書いた。
- 目的: (1) リポジトリの現状を 1 枚にまとめる、(2) 0.2.0 のあとに進める WP を順に並べる。
- 正典は [roadmap.md](../roadmap.md)・[architecture.md](../architecture.md)・[features.md](../features.md)。この文書は計画を変えない。
- **公開（タグ・Release）はしない。** 時期はユーザーが決める（roadmap の「いま残っているもの」）。

## 1. 現状

| 項目 | 状態（2026-11-26） |
| --- | --- |
| セッション | S001〜S383（33 日間、2026-10-18〜11-19）。S385 が作業中 |
| 版 | 0.2.0 に揃えてある。タグ 0 件・Release 0 件。CHANGELOG は `## [0.2.0] - 2026-11-17` |
| 規模 | 追跡しているファイル 2178、Rust の library crate 25、ADR 40、試験 1129 本（S383 の `mise run check`） |
| CI | main の push の ci は 2026-11-19 に成功。毎週の全体検査は 2026-11-22 に成功、`libraries.yml` は 2026-11-23 に成功 |
| open の issue | 3 件（#4 tsit45 の chart の折り目、#45・#46 lowering・初期化の回数）。どれも前に見送りを決めたもの |
| 検査（MSL 566 本） | OK 369・NG 13・GM-U 184・panic 0（[msl-funnel.md](../msl-funnel.md)） |
| 実行（MSL） | 356 本を実行（[msl-sim.md](../msl-sim.md)）。roadmap の表では実行できる 312・管に収まる 303 / 311 |
| Track B（自前の段） | parse 566 / 566、resolve 566 / 566、flat 565 / 566。Rumoca と比べられた 532 本のうち、変数の名前が一致 529・方程式の数が一致 517（[frontend-diff.md](../frontend-diff.md)） |
| 全体検査の取り直し | `msl:funnel`・`msl:sim`・ソルバの表は S344 のあと回していない |
| Rumoca | v0.10.2 で固定。v0.10.4 への版上げ（S338）は中止のまま |

### 面ごとの状態

| 面 | 状態 |
| --- | --- |
| CLI `globe` | check・simulate・fmt・lint・lsp・fmu（export・info・run・cosim・ssp-export）・results・flat・graph・deps |
| Desktop（Tauri）・ブラウザ・Android | Svelte の UI を共用。bundle と APK は workflow の artifact まで（署名なし） |
| VS Code の拡張 | 3 OS の e2e が通る。Marketplace には出していない |
| 言語 API | C・Zig・Julia・Elixir・Gleam・Python の 6 言語で参照シナリオが通る |
| 整形・lint のウェブアプリ | 8 実装（actix・axum・loco・rocket・FastAPI・Astro・Phoenix・Wisp）と Streamlit・marimo |
| FMI | Export（P5a・P5b、FMI 2.0・3.0）、Import（CS・ME）、マスター、SSP 2.0.1 の最小版 |

## 2. S385 の監査の結果

ponytail-audit を 8 つの領域に分けて回した（コードを読んだだけの指摘）。指摘は 32 件。採否は [レビュー記録](../../log/review/2026-11-26-s385-audit-fixes-3-ponytail-audit.md)。

| 重さ | 件数 | S385 で直す | 持ち越し（WP-A） |
| --- | ---: | ---: | ---: |
| Must | 9 | 9 | 0 |
| Should | 19 | 12 | 7 |
| Nice | 4 | 2 | 2 |

指摘の多くは「壊れた入力で止まらない・落ちる」型（入れ子の深さ、ダイヤモンド継承の 2^k、大きさ 0 の次元、長い接頭辞の列）と、「緑になるが検査していない」型（CI の計画が日本語のパスを読めない、`tee` で終了コードが消える）だった。

## 3. 今後の WP

順に進める。1 つの WP は 1 セッション（worktree・スライド・解説書・作業記録）。

| 順 | WP | 中身 | 触る所 | 完了条件 |
| ---: | --- | --- | --- | --- |
| 1 | S385 `audit-fixes-3`（作業中） | 監査の 23 件を再現して直す | resolve・flat・syntax・fmt・graph・facade・fmi-import・lsp・VS Code・CI・フック・Svelte | `mise run check` と `msl:diff-frontend`（回帰 0）、main の CI が成功 |
| 2 | WP-A1 `web-consistency` | ウェブアプリ 8 実装の食い違い（知らない規則名が 500、本文の上限が 1 MiB と 2 MiB）、lint の `line-too-long` の探し直し、`write_atomically` の退避、「名前を付けて保存」の拡張子 | web-*・FastAPI・Astro・Phoenix・Wisp・fmt の `lint.rs`・cli・`tauri-backend.ts` | 8 実装が同じ入力に同じ種類の応答を返す試験 |
| 3 | WP-A2 `resource-caps` | 出力の上限を「点数 × 列の数」にする（sim と fmi-import）、FMU の展開の上限を 1 回の実行の合計にする、salsa の入力を開き直しで使い回す、LSP の相対の `--library` を絶対にそろえる | sim の `settings.rs`・fmi-import・db・lsp | それぞれ直す前なら落ちる試験 |
| 4 | WP-B1 `omc-compare-library` | `omc-compare` に `--library`・`--package` を足し、`GlobeModeValidation` を omc と比べる（[mos の検討](../research/mos-automation-2026-11-26.md) の案 A） | xtask の `omc.rs`・`main.rs`、`mise.toml` | `GlobeModeValidation` の S5 の一致が表に出る |
| 5 | WP-B2 `omc-flat` | レビューの `dd.py` を xtask に入れ、再現の `.mo` を回帰にする（案 B） | xtask、flat の変数の一覧を出す口 | 11 回目のレビューの再現 42 通りが一致 |
| 6 | WP-C `full-inspection` | `gh workflow run msl-sim.yml`（funnel・sim・ソルバの表）と手元の `mise run msl:omc` を取り直し、報告を更新する | `doc/msl-*.md`・`doc/omc-compare.md`（生成物） | S344 からの本数の変化を作業記録に書く |
| 7 | WP-D Track B の残り | B3 が断る 89 本（`unsized-array` 47・`stream` 21 ほか）、flat の方程式の数 11 本 | flat | `frontend-diff.md` の本数が増え、回帰 0 |

- 2〜4 は所有するファイルが重ならないので並行で出せる（cargo を重く回すのは 4 本まで）。5 は 4 のあと、6 は 1〜3 を main に入れたあと。
- 7 は 1 本ずつが大きいので、6 の数字を見てから切る。

## 4. ユーザーの判断を待つもの

WP にしない。roadmap の「いま残っているもの」の表と同じ。

- 0.2.0 の公開の時期と範囲（GitHub の Release だけで出すと決まっている。タグを打つのはユーザー）
- 署名と更新の鍵（secret は 0 件）
- Rumoca の rev（0.2.0 は v0.10.2 で固定）
- 上流の issue の提出（下書き 39 件）
- main の未追跡の `.agents/` と `skills-lock.json`（yomiyasu のスキル。2026-11-08 から置かれたまま。コミットするか `.gitignore` に入れるか）
