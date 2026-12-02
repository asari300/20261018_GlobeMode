# Modelica の整形の規則（`globe-mode-fmt`）

S053 でユーザーと対話して決めた既定の形。実装は `src/Rust/mod/globe-mode-fmt`（依存 0、wasm と CLI でそのまま使える）。
入口は `globe fmt` / `globe lint`、LSP の `textDocument/formatting`、wasm の `format` / `lint`、ブラウザ UI の「整形」。設計の判断は [ADR-0024](adr/0024-own-formatter-and-lint.md)。

## 1. 規則

| 項目 | 既定 |
| --- | --- |
| インデント | 空白 2（`--indent 4` で明示したときだけ 4） |
| 行幅 | 80 桁（文字単位）。収まらない呼び出し `Name(` と配列 `{` は開き括弧で改行し、中身を 1 段下げ、閉じ括弧を元の段に単独で置く |
| 引数の詰め方 | 収まる引数は同じ行に詰める。展開した引数の後と、並べ替えのグループの境目では必ず改行する |
| 図形プリミティブの引数の並べ替え | `annotation(…)` の中の `Rectangle` `Ellipse` `Polygon` `Line` `Text` `Bitmap` だけ（S211。`extends Pkg.Line(R = 1)` や関数・record の呼び出しなど、annotation の外の同じ名前は触らない）。順は ① 位置・形状（`visible origin rotation extent radius smooth startAngle endAngle closure`）→ ② `points arrow arrowSize` → ③ `fillColor fillPattern` → ④ `lineColor pattern lineThickness borderPattern` → ⑤ その他（元の順）。位置引数が混ざっていれば並べ替えない |
| `annotation` と `Documentation` の引数の並べ替え（S061） | `annotation(…)` は `experiment` → `Diagram` → `Icon` → `Documentation` → その他（`uses` など、元の順）。`Documentation(…)` は header（`__OpenModelica_infoHeader`）→ `info` → `revisions` → その他。ユーザーの指定は experiment → Diagram → Documentation で、`Icon` は `Diagram` の隣に置いた。整形が並べ替え、lint の `annotation-order` が通知する |
| `origin` の補完 | annotation の中の図形プリミティブに `origin` が無ければ `origin = {0, 0}` を足す。`--no-insert-origin`（`Options.insert_origin = false`）で止められる |
| 空行 | `within …;` の後、クラス頭（`model X "…"`）の後、`end X;` の前に 1 行。`equation` `algorithm`（`initial` 付きも）の前後に 1 行（S061。`--no-blank-around-sections`、`Options.blank_around_sections = false`、VS Code の `globeMode.blankAroundSections` で止められる）。連続する空行は 1 つに畳む。ほかは書いたとおり |
| 節の段 | `equation` `algorithm` `initial …` `public` `protected` と、クラス直下の `annotation(` は**クラスと同じ段**。宣言・式・入れ子のクラスは 1 段下げる。`if` / `for` / `while` / `when` の中は 1 段下げ、`else` と `end if;` は開いた段に戻す |
| 空白 | 二項演算子（`= := + - * / < > <= >= == <> .+ .- .* ./ .^`）の両側に 1 つ。カンマは後ろだけ。`^` `:` `.` は詰める。単項の `-` `+` は詰める。括弧の内側に空白なし。識別子と `(` `[` は詰める（`der(x)`、`x[1]`、`annotation(`）。`if (` `then (` など予約語の後ろの `(` は空ける |
| 修飾子の `=` | `start = 1`（詰めない。リポジトリの Modelica と同じ） |
| 行末 | 行末の空白を消し、末尾に改行 1 つ。改行コードは入力に CRLF があれば CRLF |
| `Documentation` の HTML（S062） | `Documentation(…)` の `name = "…"` の文字列がタグを含めば、開きの `"` の後で改行し、HTML を 1 段下げて書き、閉じの `"` を引数の段に置く。ブロックの要素は 1 行ずつで中身を 1 段下げ、中身が文字とインラインの要素（`b` `i` `a` `code` `span` など）だけなら 1 行（`<h1>The Infomation</h1>`）。先頭の文字は開きタグの行に続ける（`<ul>List`）。`<html><head>…</head><body>` と `</body></html>` は 1 行にまとめる。変えるのは空白だけ（文字の中の空白の並びは 1 つに畳む）。`<pre>` `<textarea>` `<script>` `<style>` を含むもの、`<` の閉じないものは触らない。lint はしない。`--no-format-html`、`Options.format_html = false`、LSP の `formatHtml`、VS Code の `globeMode.formatHtml` で止められる |
| 触らないもの | 上の HTML のほかは、文字列とコメントの中身。行コメントは元の行に残す。引数と同じ行の行コメントは、`,` の前後どちらにあっても引数に付き、`,` はコメントの前に置く（`a, // c`。S343、#63）。`annotation(…)` の並べ替えでもコメントは引数と一緒に動く。コメントだけの行にあるコメントは次の引数の頭に付き、並べ替えの名前は頭のコメントを飛ばして引くので、そのコメントも引数と一緒に動く（`annotation(…)`・`Documentation(…)`・図形プリミティブ。S346。次のトークンは 1 段深く字下げされる。`Documentation` の `info = "…"` の HTML 整形は、頭にコメントがあると効かない）|
| 壊れた入力 | 括弧や `end` が合わない（`if` を `end for;` で閉じるなど、種類の違う `end` も。S192）・`;` が抜けているときは、本文に触らず `Err`（CLI は終了コード 1） |

括弧の入れ子は 256 段まで（越えると `Err`。S211）。`if`・`for`・`while`・`when` とクラスの入れ子も 256 段まで（字下げが段数に比例し、出力が段数の 2 乗に膨らむため。S385）。先頭の UTF-8 の BOM は整形せず、出力の先頭に残す（lint は BOM を除いて読む）。

安全装置: 整形の出力を字句解析し直し、空白以外のトークン列が意図した列（並べ替えと `origin` の補完を適用したもの）と一致しなければ `Err` にして本文を変えない。

## 2. 例

Before（`src/Rust/mod/globe-mode-fmt/tests/data/objects_before.mo`）は次のとおり。

```modelica
within Alfheim;
model Objects_Before
  annotation(
    Diagram(graphics = {Rectangle(fillColor = {7, 84, 112}, fillPattern = FillPattern.Solid, borderPattern = BorderPattern.Raised, extent = {{-100, 100}, {100, -100}}, radius = 25), Polygon(origin = {0, 40}, fillColor = {207, 241, 244}, fillPattern = FillPattern.Solid, points = {{0, -40}, {-80, 0}, {0, 40}, {80, 0}, {0, -40}})}));
end Objects_Before;
```

After は次のとおり（抜粋。全文は `objects_after.mo`）。

```modelica
within Alfheim;

model Objects_Before

annotation(
  Diagram(
    graphics = {
      Rectangle(
        origin = {0, 0}, extent = {{-100, 100}, {100, -100}}, radius = 25,
        fillColor = {7, 84, 112}, fillPattern = FillPattern.Solid,
        borderPattern = BorderPattern.Raised
      ),
      Polygon(
        origin = {0, 40},
        points = {{0, -40}, {-80, 0}, {0, 40}, {80, 0}, {0, -40}},
        fillColor = {207, 241, 244}, fillPattern = FillPattern.Solid
      )
    }
  )
);

end Objects_Before;
```

## 3. lint の規則

| 規則 | LSP のコード | 中身 |
| --- | --- | --- |
| `line-too-long` | `GM-L0001` | 整形しても行幅を超える行（長い文字列など） |
| `class-name-pascal-case` | `GM-L0002` | クラス名が大文字で始まらない（function は除く） |
| `missing-description` | `GM-L0003` | 長いクラス（`end` を持つもの）に説明の文字列が無い |
| `annotation-order` | `GM-L0004`（通知の重さ） | `annotation(…)` と `Documentation(…)` の引数が 1 章の順でない（S061）。整形で直る |
| `connect-type-mismatch` | `GM-L0005` | `connect(a, b)` の両端のコネクタの型が合わない（S062）。名前が違っても中身（変数の名前・flow / stream・型）が同じなら合うとみなす（`PositivePin` と `NegativePin`、`RealInput` と `RealOutput`）。型を解決できない端（`--library` で読んだ MSL の型、開いていないファイルの型）は判定しない。`globe lint` は渡したファイルをまとめて見る |

`globe lint --disable <rule>` か、設定ファイルの `[lint] disable`（5 章）で止められる。意味の検査（S0〜S10）は従来どおり `globe check` と LSP の診断。

## 4. 使い方

```bash
globe fmt .                         # カレントディレクトリの下の .mo を整形（ruff format に近い。パスは必須）
globe fmt src/Modelica a.mo         # ファイルとディレクトリを混ぜてよい
globe fmt --check .                 # 書き換えず、整形が要るファイルを列挙して終了コード 1
globe lint .                        # カレントディレクトリの下を lint
globe fmt - < a.mo                  # `-` は標準入力 → 標準出力（lint も同じ）
echo 'model M end M;' | globe fmt --json -   # 標準入力（ウェブアプリの契約）。{"ok":true,"text":"…","error":null}
```

ディレクトリの辿り方は ruff に倣う（S060）。

- `.gitignore` に書いたものと、隠しディレクトリ（`.git` や `.venv` など）は辿らない。git の外でも `.gitignore` を読む。明示したファイルは除外しない。
- 壊れたファイルがあっても残りを続け、最後に要約（「3 ファイルを整形した、66 ファイルは変更なし」）を出す。壊れたファイルがあれば終了コード 2。
- 標準入力を読むのは `-` を渡したときだけ（`--json` でも同じ。ウェブアプリは `globe fmt --json -`）。パスも `-` も無ければ、使い方の 1 行を出して終了コード 2（S199。以前は入力がパイプなら標準入力を読み、`--check` が何も検査せず 0 で終わった。S209 で `--json` のパスなしの例外も無くした）。

VS Code では拡張 [src/VSCode/globe-mode](../src/VSCode/globe-mode/README.md)（S059）を入れると、Shift+Alt+F（拡張が `.mo` に割り当てる。S060）で整形し、lint は編集中に波線で出る。保存時の整形は設定 `globeMode.formatOnSave`（既定はオフ）。拡張は `.mo` の既定を `editor.tabSize: 2` にする（LSP の整形は tabSize をインデントに使うため）。

## 5. 設定ファイル `globe-mode.toml`（S130）

ruff の `ruff.toml` に倣い、プロジェクトの設定ファイルで整形と lint の設定を決める。書いていないキーは既定。

```toml
[fmt]
indent = 2                    # 1 段のインデントの空白の数
width = 80                    # 行幅
insert_origin = true          # 図形プリミティブに origin = {0, 0} を足す
blank_around_sections = true  # equation / algorithm の前後に空行
format_html = true            # Documentation の HTML を整える

[lint]
disable = ["missing-description", "GM-L0004"]  # 規則の名前でも LSP のコードでもよい

[check]
frontend = "native"           # LSP の診断を自前の段で出す（S313。既定は "rumoca"）
```

- 探し方: CLI は対象のファイル（標準入力ならカレントディレクトリ）から上へたどって最初の `globe-mode.toml`。ファイルごとに探すので、サブディレクトリに別の設定を置ける。LSP は `initialize` の `rootUri`（無ければ `rootPath`）から上へたどって最初のもの。無ければ既定。
- 優先: CLI はコマンドラインの引数（`--indent`・`--width`・`--no-…`）が設定ファイルより優先し、`--disable` は `[lint] disable` に足す。LSP の `textDocument/formatting` は、設定ファイルがあれば `indent` に `tabSize` ではなく設定ファイルの値を使う（ruff と同じ。無ければ従来どおり `tabSize`）。拡張の追加のキー（`insertOrigin` など）は設定ファイルより優先する。
- **`[check] frontend`（S313）**: `"rumoca"`（既定）か `"native"`。LSP の診断（`publishDiagnostics`）を自前の段（S0〜S6。[ADR-0039](adr/0039-native-cst-parser.md)）で出す。LSP の build が feature `native` を持つときだけ効き（CLI の `globe lsp` は持つ。wasm は持たない）、持たない build では `GM-U0006` が出る。`globe/check` の要求は変えていない。
- 誤り: 知らない表・キー・規則、型の違う値は誤り。CLI は終了コード 2、LSP は `window/showMessage` で知らせて既定で続ける。LSP は `workspace/didChangeConfiguration` で読み直し、開いている文書の診断を出し直す。
- wasm とブラウザ UI は設定ファイルを読まない（引数で渡す）。LSP の独自の要求 `globe/format`・`globe/lint` は、設定ファイルがあればそれを土台にする（S143）。`globe/format` の `indent` は設定ファイルが勝ち、設定ファイルが無いときだけ params の値を使う（S214）。読む処理は `globe-mode-fmt` の feature `config`（`LintOptions::from_toml`・`LintOptions::find`）で、CLI と LSP だけが立てる（[ADR-0024](adr/0024-own-formatter-and-lint.md)）。

S053 の時点では `src/Modelica/` の 69 ファイルすべてが整形で変わる状態で（空行の規則のため）、既存ファイルの書き換えはしていなかった。S189 で `globe fmt src/Modelica` を通してあり、`globe fmt --check src/Modelica` を CI と `mise run check` で回す。
