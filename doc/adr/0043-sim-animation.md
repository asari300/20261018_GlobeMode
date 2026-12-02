# ADR-0043 実行の結果のアニメーション: DynamicSelect は Rust が式の木にして UI が評価し、3D は three.js を推薦する（判断待ち）

- 状態: Accepted（2026-12-02、S386。決定 1・2）。決定 3（three.js を足す）は Proposed で、ユーザーの判断待ち
- 関係: [ADR-0037](0037-icon-diagram-as-shape-data.md)（Icon・Diagram を形のデータにして UI が描く）の続き。プランは [doc/plan/2026-12-02-sim-animation.md](../plan/2026-12-02-sim-animation.md)

## 背景

- ユーザーの指示（2026-12-02）: 実行の後のアニメーションに対応する。MultiBody などの 3D。`DynamicSelect` は必須。
- Modelica 仕様 3.6 の 18.6.6 は、`DynamicSelect(編集の状態の値, 編集でない状態の値)` の 2 番目に変数を参照する式を許す（<https://specification.modelica.org/maint/3.6/annotations.html#variable-graphics-and-schematic-animation>、確認日 2026-12-02）。いつ評価するかは規定が無い。
- S244 からの Icon・Diagram は Rust（`globe-mode-fmt`）が字句だけで形のデータにし、`DynamicSelect` は 1 番目の値だけを使っていた。
- MSL 4.1.0 の `DynamicSelect` は 106 個で、`if b then {色} else {色}` が 83 個、`String(…)` が 11 個、四則が 10 個、`max`・`min` が 2 個（プランの 2 章）。
- MultiBody の `Visualizers.Advanced.Shape` は、位置・回転行列・大きさ・色が結果の列に残るが、`shapeType` は文字列の parameter で結果に残らない（プランの 3 章）。
- CLAUDE.md: `src/Svelte` に業務ロジックを置かない。

## 決定

1. **式の解析は Rust、評価は UI。** `globe-mode-fmt` の `dynamic.rs` が 2 番目の引数を小さな式の木にし（数・真偽・文字・変数・配列・単項・二項・`if`・関数 16 個）、`Shape::dynamic` に属性ごとに載せる。読めない式・対応しない属性は静的な値に落とし、`dynamic_dropped` に数える。UI（`dynamic.ts`）は木をたどって結果の値で計算するだけ（式の文字列を UI で解析しない。`eval` も使わない）。
2. **評価する時と値。** 実行のあと、実行したモデルと同じクラスの図・アイコンだけを、時刻のスライダーで選んだ「その時刻以下の最後の点」の値で描き直す。部品の中の式は `部品名.変数` で引き、結果に無い変数は静的な値。本文を変えたら静的な表示に戻す（結果と本文が合わなくなるため）。動きを減らす設定（`prefers-reduced-motion: reduce`）では自動で再生しない。
3. **（Proposed）3D は three.js（MIT）で描く。** 自前の WebGL・Canvas への投影と比べた（プランの 5.1）。形の種類・深さ・照明・カメラの操作を自前で書くより小さく、ライセンスも許可の範囲。3D のビューは動的 import にして初回の束を増やさない。足すかどうかはユーザーが決める。それまでは Rust の口（`globe_mode_sim::anim3d`。結果の列から Shape と各時刻の姿勢を出す）の試作だけを置き、wasm・UI には出さない。

## 結果

- 良い点: 解析が Rust にあるので、VS Code の側のパネル・ほかの UI も同じ木を使える。読めない式は数として見える（`cargo test -p globe-mode-fmt --lib msl_dynamic_select -- --ignored --nocapture`）。
- 限界: 補間しない（出力の間隔が粗いと動きが段になる）。結果の型を見ないので、Integer・Boolean は列の数値で扱う。`%k` の置き換え、部品の配列の Shape、VS Code の側のパネルは持ち越し。
- 3D は決定 3 の判断のあと。判断が「足さない」なら、Canvas 2D への投影（深さは描く順）を代わりに検討する。
