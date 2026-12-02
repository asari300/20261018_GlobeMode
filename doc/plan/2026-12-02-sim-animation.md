# 実行の結果のアニメーション（DynamicSelect と MultiBody の 3D）のプラン（2026-12-02、S386）

ユーザーの指示（2026-12-02）: 「シミュレーション終了後のアニメーションに対応する。MultiBody などの 3D アニメーション。DynamicSelect は必須。」

設計の判断は [ADR-0043](../adr/0043-sim-animation.md)。この文書は調べた事実と段取りをまとめる。

## 1. 規格

- Modelica 仕様 3.6 の 18.6.6「Variable Graphics and Schematic Animation」（<https://specification.modelica.org/maint/3.6/annotations.html#variable-graphics-and-schematic-animation>、確認日 2026-12-02）。
  - 図形の注釈の値（座標・色・文字など）は、クラスの変数に依存してよい。
  - `DynamicSelect` は 2 引数の関数呼び出しの形。1 番目は編集の状態の値で、リテラルの式でなければならない。2 番目は編集でない状態の値で、変数を参照してよい。
  - ツールが 2 番目の式をいつ・どう評価するかの規定は無い（例は液面と色のタンク）。GlobeMode は「実行のあと、結果のある時刻の値で評価する」と決めた（ADR-0043）。

## 2. MSL 4.1.0 での使われ方（`data/msl`、2026-12-02 に数えた）

`DynamicSelect(` の呼び出しは 106 個（26 ファイル。文字列としては 27 ファイル・113 か所で、残りは説明文の中）。数え方は `cargo test -p globe-mode-fmt --lib msl_dynamic_select -- --ignored --nocapture`（Rust の解析で式の木にできた数も出す。結果は 4 章）。

| 属性 | 個数 |
| --- | --- |
| `fillColor` | 44 |
| `lineColor` | 33 |
| `textString` | 11 |
| `extent` | 10 |
| `points` | 7 |
| `textColor` | 1 |

| 式の形 | 個数 | 例 |
| --- | --- | --- |
| `if b then {色} else {色}` | 83 | `Blocks.Interfaces` の Boolean の入出力（`if y then {0,255,0} else {235,235,235}`）、`StateGraph` の `active`、`Blocks.Sources.BooleanExpression`、`Fluid.Valves` の `open`、`Blocks.Continuous` の `use_reset` で折れ線を変える `points` |
| `String(x, significantDigits = d, minimumLength = m)` | 11 | `Blocks.Interaction.Show.RealValue`（`String(showNumber, significantDigits=significantDigits)`）、`Fluid.Vessels.OpenTank` の液面 |
| 四則（`level/height` など） | 10 | `Fluid.Vessels.OpenTank`・`Thermal.FluidHeatFlow.Components.OpenTank` の液面の `extent`、`Electrical.Batteries` の SOC、`Fluid.Valves` の開度の `points` |
| `max`・`min` を含む | 2 | `Fluid.Fittings` の管の太さ |

温度で色を変える Thermal の部品は MSL 4.1.0 には無かった（`DynamicSelect` を使うのは上の 26 ファイルだけ）。変数は部品の中の名前（`level`・`y`・`height` など）で、parameter も含む。

## 3. MultiBody の Shape が結果にどう残るか

`globe simulate -L data/msl -m Modelica.Mechanics.MultiBody.Examples.Elementary.DoublePendulum -o dp.csv`（release、10.5 s、最大 RSS 229 MiB）の列は 1303 本（time を含む）。

- `Visualizers.Advanced.Shape` の部品で、列が揃うもの（`<名前>.r_shape[1]` を目印に数えた）は 12 個: `boxBody1.frameTranslation.shape`・`boxBody2.frameTranslation.shape`・`revolute1.cylinder`・`revolute2.cylinder`・`world` の軸の矢印 8 個。
- 1 つの Shape に残る列: `r[1..3]`（世界の座標の位置）、`R.T[i,j]`（世界 → 部品の回転。9 本）、`R.w[1..3]`、`r_shape[1..3]`、`lengthDirection[1..3]`、`widthDirection[1..3]`、`length`・`width`・`height`、`color[1..3]`、`specularCoefficient`、`extra`。parameter も列に入る。
- **`shapeType`（`"box"`・`"cylinder"`・`"cone"` など）は文字列の parameter なので、CSV にも MAT にも無い。** 自前の flat（`cargo xtask diff-frontend --class … --dump`）には束縛が残る: `boxBody1.frameTranslation.shapeType = "box"`、`boxBody1.frameTranslation.shape.shapeType = boxBody1.frameTranslation.shapeType`（1 段の参照）。3D の描画には flat から文字列の parameter を引く口が要る。
- 部品の配列（`world.x_label.cylinders`）は列の名前が `world.x_label.cylinders.R.T[1,1,1]` のように配列の次元が後ろに付く。試作では拾わない（文字のラベルなので、描かなくても振り子は見える）。
- 道の違い: 上の CSV は既定の道（`globe simulate`）の結果。自前の道（Track B）の flat も同じ変数を持つ（`--dump` の 4052 行に Shape の変数がある）。どちらの道でも、結果に Shape の列が残ることを、ここでは既定の道で確かめた。自前の道で実行したときの列は【未確認】。

## 4. DynamicSelect の段取り（S386 で実装）

1. Rust（`globe-mode-fmt` の `dynamic.rs`）が `DynamicSelect` の 2 番目の引数を字句から式の木（数・真偽・文字・変数・配列・単項・二項・`if … elseif … else`・関数 16 個）にする。添字は整数のリテラルだけ。読めない式（`x[i]`・知らない関数・`for` の配列の構築子など）は None。
2. `icon.rs` の `Shape` に `dynamic`（UI の属性名 → 式）・`dynamic_dropped`（静的な値に落とした数）・`hidden`（`visible = DynamicSelect(false, …)`）を足す。対応する属性は `extent`・`points`・`origin`・`rotation`・`fillColor`・`lineColor`（Line は `color`）・`textColor`・`textString`・`visible`。それ以外（`lineThickness` など）は落として数える。
3. LSP・wasm の JSON（`globe-mode-lsp` の `icon.rs`）は式を `["var", "level"]`・`["if", …]` のような配列で送る。口（wasm の `icon`・`diagram`、LSP の `globe/icon`・`globe/diagram`）は変えずに欄を足しただけ。
4. UI（`src/Svelte/src/lib/dynamic.ts`）は木をたどって評価するだけ。`SimAnimation.svelte` が時刻のスライダー・再生 / 一時停止・速さ（×1 で全体を 10 秒）を出し、`DocsPanel.svelte` が選んだ行の値で図とアイコンを描き直す。部品の中の式は `部品名.変数` で引く。結果に無い変数・評価できない式は静的な値。時刻は「その時刻以下の最後の点」（補間しない。Boolean が 0.5 にならない）。
5. 表示の条件: 実行したモデルと、図・アイコンのクラスが同じとき。本文を変える・別の結果（タブの切り替えなど）になると操作を消して静的な表示に戻す。`prefers-reduced-motion: reduce` のときは自動で再生せず、最後の時刻を出す。

MSL の 106 個（26 ファイル）は**すべて式の木にできた**（読めない 0。2026-12-02 に上の ignored の試験で数えた）。

## 5. 3D（MultiBody）の段取り

### 5.1 描画の手段の比較

| 手段 | 依存・ライセンス | 大きさ | Android の WebView | 手間 |
| --- | --- | --- | --- | --- |
| three.js を足す | npm `three` 0.187.0、MIT（`npm view three license`、確認日 2026-12-02） | `build/three.core.min.js` 422,062 B + `three.module.min.js` 392,177 B（<https://cdn.jsdelivr.net/npm/three@0.187.0/build/>、確認日 2026-12-02。core を gzip -9 で 105,260 B）。tree-shaking 後の束の増え方は【未確認】 | WebGL 1 / 2 で動く。API 34 のエミュレータの WebGL の有無は【未確認】（android.yml の起動の確認で見る） | 小さい。箱・円柱・円錐・球は組み込みの形、照明・深さ・カメラの操作（OrbitControls）がある |
| 自前の WebGL | 足さない | 数百行 | 同上 | 大きい。形の網・照明・深さ・カメラを自分で書く |
| Canvas 2D・SVG に投影 | 足さない | 百数十行 | どこでも動く | 中くらい。深さは描く順（画家のアルゴリズム）で近似し、交わる形は誤る。照明は面の向きで濃淡を付ける程度 |

### 5.2 推薦

**three.js を足す**（ユーザーの判断が要る。ADR-0043 の「決定 3」）。理由: MultiBody の `shapeType` は box・cylinder・cone・sphere・pipe・beam・gearwheel・spring と多く、深さの正しい重なりと照明・回転・拡大のカメラが要る。自前の WebGL は同じものを書き直すことになり、投影は振り子より複雑な機構（`Examples.Loops.EngineV6` など）で破綻する。ライセンスは MIT で許可の範囲（[doc/licenses.md](../licenses.md)）。

足すと決まったら:

1. `/add-dependency` の手順で `three` を `src/Svelte/package.json` に足し、`doc/licenses.md` の npm の表を更新する（S380 の npm のライセンス表・SBOM に自動で入る）。
2. 3D のビューは別の部品（`src/Svelte/src/lib/MultiBody3d.svelte`）にし、three.js は動的 import で 3D を開いたときだけ読む（初回の束を増やさない）。
3. Rust の口（S386 で試作した `globe_mode_sim::anim3d`）を wasm・LSP に出す。`bodies(列の名前, 束縛)` の束縛は、実行のときの flat から文字列の parameter を引く（Rumoca の道でも自前の flat を作るか、Rumoca の flat の束縛を引く。どちらにするかは実装のときに決める）。
4. 試験: DoublePendulum の箱 2 つ・円柱 2 つの位置が、Rust の `pose` と同じになること（UI の試験で 3D の canvas の中身は見ない）。
5. 対象外の形（`"modelica://…"` の外部の形状ファイル・`FixedShape` の `extra` の細かい形）は箱で描き、その旨を出す。

### 5.3 S386 で試作した口

`src/Rust/mod/globe-mode-sim/src/anim3d.rs`:

- `bodies(names, binding) -> Vec<Body>`: 結果の列の名前から Shape を探し、列の番号を持つ。`shapeType` は `resolve_string`（束縛の参照を 8 段までたどる）で引く。
- `pose(body, value) -> Pose`: ある時刻の位置（`r + Tᵀ r_shape`）・軸（長さの向き・幅の向き（直交化）・その外積を世界の座標へ）・大きさ・色。
- 単体試験は z 回りに 90 度回した箱の位置と軸（DoublePendulum の列の名前の形）。wasm・UI には出していない。

## 6. 持ち越し

- VS Code の側のパネルのアニメーション（`shape-svg.ts` は共有だが、拡張の webview に結果が無い）。
- 3D の描画 → 2026-12-03 にユーザーが three.js を承認し、S395 で実装した（[ADR-0043](../adr/0043-sim-animation.md) の付記）。持ち越しは VS Code の側のパネル・部品の配列の Shape・pipe / spring の本来の形・World の `n`。
- `%k` の置き換え（S244 から無し）と、`DynamicSelect` の静的な側が `%` を含むとき。
- 部品の配列の Shape（`cylinders[2]`）、`String(…)` の `format` 引数、Integer・Boolean・列挙の結果の型（今は結果の列の数値だけで判断する）。
- 補間（今は「その時刻以下の最後の点」）。
