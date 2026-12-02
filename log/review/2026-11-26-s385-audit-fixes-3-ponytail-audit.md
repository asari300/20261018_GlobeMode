# S385 `audit-fixes-2` のレビュー（ponytail-audit）

| | |
| --- | --- |
| 日付 | 2026-11-26 |
| ブランチ | `feature/s385-audit-fixes-3` |
| 対象 | main `86013355`（S383 まで）のリポジトリ全体。8 つの領域に分けた |
| レビュアー | ponytail-audit 5.3.2（領域ごとに Sonnet / high のサブエージェント 1 体。コードを読んだだけで、ビルドも実行もしていない指摘） |
| 依頼の文面 | 領域ごとに、具体的な入力と誤った結果を `file:line` で示せる指摘だけを最大 6〜7 件。前のレビュー（`log/review/`）と CHANGELOG の既知の限界にあるものは落とす |
| 作業記録 | `log/work/2026-11-26-s385-audit-fixes-3.md` |

領域は、(1) cli・facade・protocol・core・fmt、(2) lsp・db・VS Code、(3) syntax・resolve・flat・dae・ir、(4) frontend・analysis・graph、(5) exec・sim・wasm、(6) FMI と言語のラッパ、(7) Svelte・Desktop・ウェブアプリ、(8) xtask・workflow・フック。

## 指摘（原文のまま）

報告は英語だった。要点を日本語に写す（番号は S385 で振った通し番号）。

| # | 重さ | 場所 | 指摘 | 採否 | 理由・直したコミット |
| --- | --- | --- | --- | --- | --- |
| 1 | Must | `globe-mode-fmt/src/structure.rs` の `split` | `if`・`for`・クラスの入れ子に上限が無い（256 段の上限は括弧だけ）。`if a then` を 6 万段重ねた 1 MiB の入力で、k 行目の字下げが 2k 個の空白になり、出力が N² バイト（GB）になる | 採用 | 再現した（300 段の `if` が `Ok` で返った）。`split` のループの頭で 256 段を超えたら「入れ子が深すぎる（256 段まで）」。クラスも同じスタックなので同じ上限。試験 `deep_block_nesting_is_an_error`（200 段は今までどおり整形できる） |
| 2 | Must | `globe-mode-fmt/src/lint.rs` の `on` | 規則が止めてあるかをクラスごとに 2 回、`disable` の一覧を頭から探す。Rust のウェブアプリ 4 種は `disable` の長さを見ないので、クラス 11.5 万 × `disable` 22.5 万で 5e10 回の比較になる | 採用 | 再現した（クラス 2 万 × `disable` 2 万で、debug ビルドの試験全体が約 8.6 s。直したあとは 0.061 s）。4 つの規則の入り切りを `lint` の頭で 1 度だけ引く。試験 `lint_with_many_disabled_rules_is_fast` |
| 3 | Must | `globe-mode-resolve/src/lookup.rs` の `member` | `extends` をたどるとき、訪ねたクラスを覚えない（循環の検出だけ）。段ごとに 2 つの基底を持つダイヤモンド継承で、見つからない名前 1 つに 2^k 回たどる。30 段で終わらない | 採用 | 再現した（24 段の菱形で `Real` の解決が debug ビルドで 32.9 s）。`Walk` に、見つからなかった（クラス, 名前）を覚える `missed` を足した。旗（`cycle`・`redecl`・`base_fail`・`builtin`）は立つだけなので、調べ直さなくても結果は同じ。試験 `layered_diamond_lookup_is_linear` |
| 4 | Must | `globe-mode-flat/src/flatten.rs` の `collect` | 同じダイヤモンド継承で `collect` が 2^k 回呼ばれ、経路ごとに `Item` を積む（上限は深さ 60 だけ） | 採用 | 再現した（20 段で 85 s。OOM ではなく、遅いだけで正しい結果が返った）。`collect` の呼び出しを数え、1 つのクラスの展開で 10 万回を超えたら `too-large`。MSL の 4 本（`HeatingSystem` ほか）は 1 クラス 200 回未満だった。試験 `layered_diamond_extends_is_refused` |
| 5 | Must | `flatten.rs` の `decl_dims` | 次元ごとの上限が無く、大きさの検査は積だけを見る。`Inner a[1000000000, 0]` は積が 0 で通り、`idx_names` が 10 億個の文字列を作る | 採用 | 再現した（24 GB の確保に失敗して SIGABRT）。次元 1 つが `MAX_SCALARS`（200 万）を超えたら `too-large`。`Inner a[3, 0]` は今までどおり通る。試験 `huge_dimension_beside_zero_is_refused` |
| 6 | Must | `.github/scripts/ci_plan.py` | `git diff --name-only` は既定（`core.quotepath=true`）で日本語のパスを `"\350\247…"` と引用する。`解説書.md` だけの push は docs・slides の検査が選ばれない。改名は新しい側のパスだけが載る | 採用 | 一時のリポジトリで再現した。`-z --no-renames` にして NUL で切る。試験 `ChangedFiles.test_non_ascii_path_and_rename_source` |
| 7 | Must | `ci.yml` の「npm のライセンス」、`fmu-export.yml` の MSL の例題 | `shell:` の無い step は `bash -e`（pipefail なし）で、`… \| tee` の左の失敗が消える。禁止のライセンスも `--strict` の失敗も緑になる | 採用 | `shell: bash` を足した。同じ形がほかに 2 か所あった（`fmu-export.yml` の「FMI 2.0 と 3.0」、`web.yml` の「配布物にまとめて」）ので同じに直した |
| 8 | Must | `.claude/hooks/save_session_log.py` の `save` | 単独のサロゲート（`\ud83d`）のある記録で `write_text` が落ち、前の `.md` が 0 バイトになる。生ログの写しはその後なので作られない | 採用 | 再現した。生ログを先に写し、`.md` は一時ファイルに書いて `os.replace`。読むのも書くのも `errors="replace"`。試験 `test_lone_surrogate_keeps_md_and_raw_copy` |
| 9 | Must | `save_session_log.py` の伏せ字 | `AWS_SECRET_ACCESS_KEY=…`・`SECRET_KEY=…`・`--password 値`・`password: 'hunter2'`（7 字）・`npm_…`・`glpat-…`・`AIza…`・JWT が残る。`--check` も同じ規則なので気づけない | 採用 | 8 通りとも再現した。規則を足した。コミット済みの 14 枚は前も後も取りこぼし 0 件で、新しい規則が当たる所も無い。試験 `test_more_secret_shapes`・`test_harmless_lookalikes_are_kept` |
| 10 | Should | `globe-mode-syntax/src/parser.rs` | 接頭辞を数える 3 つのループが `nth(n)` を n を増やしながら呼ぶ（1 回が O(n)）。`final` を 10 万個並べると 2 乗になる | 採用 | 再現した（`final` 5 万個で debug ビルド 95 s）。続く個数を 1 回で数える `run_len` に置き換えた（5 通りの入力の合計が 0.53 s）。試験 `long_prefix_runs_parse_in_linear_time` |
| 11 | Should | `globe-mode-graph/src/lib.rs` の `to_graphology` | `connect(R[1].n, R[2].p)` は両端が `R` になり、自己ループの辺を出す。JSON は `allowSelfLoops: false` なので UI のグラフが丸ごと誤りになる | 採用 | 再現した（`build` が両端 `R` の辺を作り、`to_graphology` がそのまま出していた）。JSON に出すときだけ両端が同じ辺を落とす（`ConnectGraph.edges` と数は変えない）。試験 `self_loop_edges_are_left_out_of_graphology` |
| 12 | Should | `globe-mode/src/lib.rs` の `linearize` | `terminate()` で 0.5 に止まったモデルを時刻 1.0 で線形化すると、0.5 の状態の行列が「時刻 1.0」として返る | 採用 | 再現した（`GlobeModeValidation.Simulation.Terminate` を時刻 1.0 で線形化すると `Ok`）。終了時刻まで届かなかった実行は「時刻 t に届く前に実行が止まった」で断る（中断も同じ）。時刻 0.25 は今までどおり。試験 `linearizing_past_a_terminate_is_an_error` |
| 13 | Should | `globe-mode-fmi-import/src/cosim.rs` | 「入力 1 つに結線 1 本」の検査が (FMU, valueReference) だけを比べる。FMI 2.0 は型ごとに番号を振るので、Real と Integer の入力が同じ番号だと 2 本目を誤って断る | 採用 | 再現した（Real の `u` と Integer の `n` が同じ番号 0 で「別の結線がもうある」）。比べる組に型を足した。同じ入力への 2 本は今までどおり断る。試験 `inputs_of_different_kinds_sharing_a_vr_are_not_duplicates` |
| 14 | Should | `globe-mode-fmi-import/src/abi3.rs` の `get_bool` | `fmi3GetBoolean` が `Vec<bool>` に直接書く。FMU が 0・1 以外を書くと不正な `bool` になる（未定義動作） | 採用 | 指摘のとおりだった。`u8` で受けて `!= 0`（FMI 2.0 の側と同じ）。0・1 以外を書く FMU が手元に無いので試験は足していない |
| 15 | Should | `globe-mode-fmi-import/src/ssp.rs` の `Ssp::open` | `ParameterBinding` ごとに、パラメータ × 部品を全部なめる。部品 1000・パラメータ 10 万で 1e11 回の比較 | 採用 | 再現した（部品 2000 × パラメータ 200 で debug ビルド 78.77 s）。パラメータの名前を `.` で切った前半を `descs` から引く形にした（0.71 s）。`.` を含む部品名と、前半が複数当たるときの動きは前と同じ。試験 `many_bindings_are_applied_by_prefix_lookup` |
| 16 | Should | `src/Svelte/src/App.svelte` の `editDiagram`・`writeModifiers` | ライブラリのタブ（読み取り専用）でも、図の部品を動かす・「ソースに書く」で本文が書き換わる。以後の検査と実行はその本文を使う | 採用 | `!own` なら断る（`format`・`askRename` と同じ守り）。手元では UI を動かしていない |
| 17 | Should | `App.svelte` の BLT・段・グラフ | 同じモデル名のまま本文を直してもう一度押すと、パネルが取り直さず前の結果のまま。BLT と段はタブを替えても残る | 採用 | 押すたびに増える数で `{#key}`。タブを替えたら 3 つとも消す。手元では UI を動かしていない |
| 18 | Should | `src/Python/streamlit/fmt_app.py`・`marimo/fmt_app.py` | UTF-8 でない `.mo` を上げると `UnicodeDecodeError` でページが止まる。Streamlit は上げる大きさの上限が既定の 200 MB | 採用 | `errors="replace"`。Streamlit は `.streamlit/config.toml` で 1 MB |
| 19 | Should | `src/VSCode/globe-mode/extension.js`、lsp の `load_config` | VS Code は `globe-mode.toml` を直しても読み直さない（Desktop は自分で通知する）。保存時の整形が古い字下げのまま | 採用 | サーバの側は再現した（`didChangeWatchedFiles` の後も字下げ 4 のまま）。`didChangeConfiguration` と同じ枝で読み直す。拡張は `globe-mode.toml` の監視を `synchronize.fileEvents` に足した。試験 `watched_config_file_change_reloads_the_config` と拡張の `save.test.mjs`。本物の VS Code では動かしていない |
| 20 | Should | `globe-mode-lsp/src/lib.rs` の inlayHint | `-L` のライブラリのファイルを編集すると `self.lib` を捨て、次の inlay hint がライブラリ全体を読み直す（MSL で約 0.6 s）。打つたびに止まる | 採用 | 再現した。`lib` を捨てさせたファイル（編集中のライブラリのファイル）の inlay hint だけ、作り直さず空を返す。ほかの文書の inlay hint は今までどおり作り直す（担当の最初の版は全部の文書で空にしていたので、親が狭めた）。試験 `inlay_hints_do_not_rebuild_a_library_dropped_by_an_edit` |
| 21 | Should | `ci.yml` の「サンプルの検査」 | `! cargo run … Unbalanced` は `bash -e` で失敗しても無視される | 採用 | `if …; then exit 1; fi` に書き換えた |
| 22 | Should | ウェブアプリ 8 実装 | 知らない規則名（形は正しい）で、Rust 4 種は 200、FastAPI・Astro・Phoenix・Gleam は 500。本文の上限は 5 実装が 1 MiB、actix・axum・loco は 2 MiB | 保留 | WP-A1。8 実装の試験を足す仕事なので別のセッションにする |
| 23 | Should | `globe-mode-db/src/lib.rs` の `set_file`・`remove_file` | 閉じて開き直すたびに salsa の入力を新しく作る（入力は消えない）。数時間でメモリが増える | 保留 | WP-A2。大きさの見積もりは読んだだけなので、測ってから直す |
| 24 | Should | `globe-mode-lsp/src/lib.rs` の `disk_files`・`in_library` | 相対の `--library` で、作業フォルダの中のライブラリを 2 回読む。作業フォルダの外のライブラリのタブがライブラリと判定されない | 保留 | WP-A2。S327（#118）の続き |
| 25 | Should | `globe-mode-fmi-import/src/lib.rs` の `unpack` | 展開の上限 2 GiB が FMU ごと。1 つの爆弾を 10 個の部品が指す `.ssp` で 20 GiB を書く | 保留 | WP-A2 |
| 26 | Should | `globe-mode-fmi-import/src/lib.rs` の `MAX_GRID_POINTS` | 上限が点数だけで、列の数を掛けていない（出力 300 × 100 万点で 2.4 GB） | 保留 | WP-A2。27 と同じ直し方 |
| 27 | Should | `globe-mode-sim/src/settings.rs` の `MAX_OUTPUT_POINTS` | 同上（変数 300 × 200 万点で 4.8 GB。wasm は 4 GiB で落ちる） | 保留 | WP-A2 |
| 28 | Should | `globe-mode-fmt/src/lint.rs` の `line-too-long` | 元の行に無い長い行ごとに `src.find` で全体を探す。1 行の `Documentation` に長い語が 1 万個あると数秒 | 保留 | WP-A1。数秒で止まり、まだ測っていない |
| 29 | Nice | `release.yml` の SHA256SUMS | `latest.json` が SHA256SUMS の後に作られ、検査和に入らない（鍵が無いいまは作られない） | 採用 | 順を入れ替え、あるときだけ対象に足す。予行の動きは変えていない |
| 30 | Nice | `src/Rust/xtask/src/main.rs` の `download` | `curl` を 1 回だけ呼ぶ（`reference.rs` は `--retry 3`） | 採用 | 同じ 2 つの引数を足した |
| 31 | Nice | `globe-mode-cli/src/main.rs` の `write_atomically` | フォルダに書けない・1 ファイルだけの bind mount のとき、`globe fmt` が書けない | 保留 | WP-A1。`shortcut:` の注記に限界として足すか、退避を足すかを決める |
| 32 | Nice | `src/Svelte/src/lib/tauri-backend.ts` の「名前を付けて保存」 | Linux で拡張子を消して保存すると、次の Ctrl+S が「拡張子が .mo でない」で必ず失敗する | 保留 | WP-A1 |

## 結論

- 採用 23 件・保留 9 件・不採用 0 件。採用の 23 件は、`shell: bash`・`curl` の引数・`latest.json` の順（7・29・30）を除いて、直す前に再現した。
- 保留は [プラン](../../doc/plan/2026-11-26-status-and-next-plan.md) の WP-A1・WP-A2 に入れた。
- レビュアーが誤った点: 4 は「OOM で落ちる」としていたが、20 段では遅いだけで正しい結果が返った（重さは変えない）。3 を直さないと 4 に届かない、という順の指摘は正しかった。
- 同じ日に別のセッションが S384（`audit2-fixes`、別の 8 件）を進めていたので、こちらは S385 に振り直した。`ci_plan.py`・`ci.yml`・lsp の `lib.rs`・`App.svelte` が重なる。
- 次回の依頼の文面へ: 修正のブリーフに「`git stash` を使わない」を書き忘れ、1 体が計測のために数秒だけ使った（失ったものは無い）。
