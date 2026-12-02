# ADR-0043 実行の結果のアニメーション: DynamicSelect は Rust が式の木にして UI が評価し、3D は three.js で描く（S395 で Accepted）

- 状態: Accepted（2026-12-02、S386。決定 1・2）。決定 3（three.js を足す）は **2026-12-03 にユーザーが承認し、S395 で実装して Accepted**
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
3. **3D は three.js（MIT）で描く（Accepted、S395）。** 自前の WebGL・Canvas への投影と比べた（プランの 5.1）。形の種類・深さ・照明・カメラの操作を自前で書くより小さく、ライセンスも許可の範囲。3D のビューは動的 import にして初回の束を増やさない。ユーザーが 2026-12-03 に足すことを承認した。Rust の口（`globe_mode_sim::anim3d`。結果の列から Shape を探し、`shapeType` を束縛から引く）を wasm・LSP に出し、UI（`MultiBody3d.svelte`）が結果の列から姿勢を出して描く（付記）。

## 結果

- 良い点: 解析が Rust にあるので、VS Code の側のパネル・ほかの UI も同じ木を使える。読めない式は数として見える（`cargo test -p globe-mode-fmt --lib msl_dynamic_select -- --ignored --nocapture`）。
- 限界: 補間しない（出力の間隔が粗いと動きが段になる）。結果の型を見ないので、Integer・Boolean は列の数値で扱う。`%k` の置き換え、部品の配列の Shape、VS Code の側のパネルは持ち越し。

## 付記（S395、2026-12-03）: 3D の実装

- **依存**: `three` 0.187.0（MIT。推移的依存 0）。`@types/three` は推移的依存が 6 個増えるので入れず、`src/three.d.ts` で any にした。[doc/licenses.md](../licenses.md) に行を足した。
- **束の大きさ**（`pnpm build`、足す前 → 足した後。dist の gzip 後）: 初回に読む `main-*.js` は 549.33 kB（188.41）→ 551.98 kB（189.39）で +2.65 kB（gzip +0.98 kB。3D のタブのボタンと呼び出しの分）。`Graph-*.js` は変わらない。3D のタブを開いたときだけ読む塊は `three.module` 742.80 kB（gzip 187.70）・`OrbitControls` 20.13 kB（4.43）・`MultiBody3d` 5.37 kB（2.91）で、合わせて gzip 約 195 kB。`MultiBody3d.svelte` も `import()` で遅延させた。
- **口**: `Workspace::anim3d(model, names)`（`globe-mode`）→ wasm の `anim3d`・LSP の `globe/anim3d`（`RPC_METHODS` は 40 に）→ `Backend.anim3d`。`names` は結果の列の名前（`time` を含む）で、返る `bodies[i]` は `name`・`shapeType`・結果の列の番号（`names` の位置 = `columns.data` の添字）。**全時刻 × 全 Shape の姿勢は運ばない**（DoublePendulum で 12 個 × 15 値 × 点数。MultiBody の大きな例題では数十 MB の JSON になりうる）。列の番号だけを返し、UI が結果の列から引く。上限は Shape 256 個（超えた数は `skipped`）で、運ぶ量は列の番号（1 個 約 30 個の整数）だけなので S393 の出力の上限（2e8 セル）と矛盾しない。
- **`shapeType`**: コンパイルしたモデルの String パラメータ（`CompiledModel::parameters()` の `ty == "String"`、`default` は束縛の字面）から、`boxBody1.frameTranslation.shape.shapeType = boxBody1.frameTranslation.shapeType` のような参照を 8 段までたどって `"box"` に行き着く。道は 1 本: 結果を Rumoca の道で作っても自前の道（`--frontend native` は検査だけ）でも、実行は Rumoca の flat から作った DAE なので、コンパイルは同じ。引けなければ箱。
- **姿勢の計算の置き場**: Shape の抽出・`shapeType` の解決は Rust。位置・軸（`r + Tᵀ r_shape`、長さの向き・幅の向きの直交化）は `lib/anim3d.ts` が結果の列の値で計算する（Rust の `pose` と同じ式の写し。式を変えるときは `tests/test_anim3d.mjs` と Rust の単体試験を同時に直す）。理由は、全時刻の姿勢を JSON で運ぶ量を避けるため（プランの 5.2、brief の「列名の参照にして UI が結果から引く」）。業務ロジックの二重化が残る点は限界に書く。
- **描画**: box・cylinder・cone・sphere を描き、それ以外（pipe・beam・gearwheel・spring・外部の形状ファイル・引けなかった shapeType）は箱で代用して数を出す。上方向は y（World の `n` は引いていない）。ドラッグで回し、ホイールで拡大、矢印キーで動かす（OrbitControls）。明暗は `theme.css` の変数（格子の色）、背景は透明。時刻の操作は 2D と同じ `SimAnimation`（スライダー・再生・速さ。動きを減らす設定では自動で再生しない）を共有する。タブを離れると部品ごと破棄し、geometry・material・renderer を `dispose`、コンテキストを解放する。WebGL が使えなければ分かる文を出して落ちない。
- **試験**: Rust の `shape_type_is_resolved_through_the_binding_chain`・`anim3d` の単体 2 本・LSP の 1 本、TS の `test_anim3d.mjs`、UI の `multibody_3d`（MSL の DoublePendulum を実行 → 3D のタブ → Shape 12 個・時刻で位置が変わる・canvas に描かれる・WebGL なしの文）。headless の Chromium（Playwright）は SwiftShader で WebGL が動く。
- **限界・持ち越し**: VS Code の側のパネル（拡張の webview に結果が無い）、部品の配列の Shape（`cylinders[2]`）、pipe・beam・gearwheel・spring の本来の形、`FixedShape` の `extra`、外部の形状ファイル（`modelica://…`。DXF など）、World の `n` による上方向、Android の WebView の WebGL の有無（エミュレータでの確認は android.yml の起動の範囲で、3D のタブは Shape がある結果を実行したときだけ開く）。
