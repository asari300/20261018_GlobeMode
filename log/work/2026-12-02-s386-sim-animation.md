# S386 `sim-animation`

| | |
| --- | --- |
| 日付 | 2026-12-02 |
| ブランチ | `feature/s386-sim-animation` |
| worktree | `.git-worktree/s386-sim-animation` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S386-sim-animation/` |
| セッション記録 | なし（親のセッションに含まれる） |

## 依頼

「シミュレーション終了後のアニメーションに対応する。MultiBody などの 3D アニメーション。DynamicSelect は必須。」DynamicSelect はこのセッションで動く所まで、3D はプラン・ADR・Rust の口の試作まで（描画の手段はユーザーの判断）。

## 決めたこと

- 解析は Rust、評価は UI（[ADR-0042](../../doc/adr/0042-sim-animation.md) の決定 1）。式の木は JSON の配列（`["var", "level"]`・`["if", …]`）で送る。口（wasm の `icon`・`diagram`、LSP の `globe/icon`・`globe/diagram`）は欄を足しただけで、名前も引数も変えていない。
- `-100` のような負の数のリテラルは `Num(-100)` に畳む（木を小さくする）。`-a*b` は `neg(a*b)`。
- 時刻の値は補間しない（Boolean の列が 0.5 にならない）。
- 表示は実行したモデルと同じクラスの図・アイコンだけ。本文を変えたら（`rev` が変わったら）、別の結果になったら静的に戻す。`App.svelte` の変更は 3 行（`animOf` の宣言・実行のあとの代入・`DocsPanel` への受け渡し）。
- 検証用のモデルは `src/Modelica` に足さなかった（`GlobeModeValidation.Simulation` は wasm:compare などが全部回すので、本数を変えない。diff-frontend の本数も変わらない）。UI の試験の中の文字列のモデル（`Level`・`Tanks`）で確かめる。
- 3D は three.js を推薦し、足していない（ユーザーの判断）。

## やったこと

- `src/Rust/mod/globe-mode-fmt/src/dynamic.rs`（新規）: 動的な式の解析器と単体試験。
- `src/Rust/mod/globe-mode-fmt/src/icon.rs`: `Val::Dyn`、`Shape::{dynamic, dynamic_dropped, hidden}`、属性の対応表 `dynamics`、試験 1 本と MSL を数える ignored の試験 1 本。
- `src/Rust/mod/globe-mode-lsp/src/icon.rs`: 式の木の JSON と試験 1 本。
- `src/Rust/mod/globe-mode-sim/src/anim3d.rs`（新規）: 3D の口の試作（`bodies`・`pose`・`resolve_string`）と試験 2 本。
- `src/Svelte/src/lib/dynamic.ts`・`SimAnimation.svelte`（新規）、`DocsPanel.svelte`・`DiagramView.svelte`・`IconView.svelte`・`shape-svg.ts`（`hidden` は描かない）・`backend.ts`・`App.svelte`。
- 試験: `src/Svelte/tests/test_dynamic.mjs`（新規、`test_ui.py` から呼ぶ）、`test_ui.py` の `sim_animation`。
- 文書: プラン、ADR-0042、features・roadmap・architecture・CHANGELOG（Unreleased）・ADR の索引。

## 検証

- MSL 4.1.0 の `DynamicSelect`: 106 個（26 ファイル）、式の木にできた 106、読めない 0（`cargo test -p globe-mode-fmt --lib msl_dynamic_select -- --ignored --nocapture`。worktree に `data/msl` の symlink を張って回した）。
- 単体試験: `globe-mode-fmt` 39 通過（ignored 1）、`globe-mode-lsp` 84 通過、`globe-mode-sim` 118 通過。UI の `test_dynamic.mjs` 通過。
- `mise run check`: fmt・clippy・unit / integration test は通過。doc-test の段で `globe-mode-lsp` が別の worktree の `globe-mode-fmt` を引いて E0432（共有 target の古いビルド）。`touch -c` のあと `cargo test --workspace --doc`・`cargo fmt --all --check`・`cargo clippy --workspace --all-targets -- -D warnings`・`cargo deny check`・`globe fmt --check src/Modelica`（75 ファイル整形済み）・`uv sync --locked` を回し直して全部通過。
- `mise run wasm:node`: 通過（Decay・ChuaCircuit・FFT、MSL の分割配信 5 本一致）。
- UI: `test_ui.py` 全体（`sim_animation` を含む）と `test_graph.py` が通過。初回は `get_by_label("時刻")` が「開始時刻」などにも当たって落ちたので、スライダーの名前を「結果の時刻」にした。
- `check_docs.py`: 全デッキ OK、相対リンク切れ 0 件。`render_slides.py`（S386 のデッキ 7 枚 × 3）: 問題 0 件。
- diff-frontend・msl:funnel・msl:sim: 対象外（自前の段・実行系・`src/Modelica` を変えていない）。

## 残したこと

- 3D の描画（three.js を足すかの判断待ち）。`anim3d` を wasm・LSP に出し、`shapeType` を flat の文字列の parameter から引く口。
- VS Code の側のパネルのアニメーション。
- 部品の配列の Shape、`%k` の置き換え、補間、結果の型（Integer・Boolean・列挙）。
