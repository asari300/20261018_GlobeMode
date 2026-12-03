# 整形・lint のウェブアプリ群（共通設計）

S053 で決めた。GlobeMode の整形器と lint（`globe-mode-fmt`、[format-style.md](format-style.md)）を、IDE の外からも使えるように、
いろいろな言語・フレームワークで**同じ機能のウェブアプリ**を作る。どのアプリも同じ契約に従う。

## 1. エンジン（計算は Rust 側だけ）

| 呼び方 | 使う側 |
| --- | --- |
| crate `globe-mode-fmt`（`src/Rust/mod/globe-mode-fmt`、依存 0） | Rust のアプリ（`path` 依存） |
| CLI `globe fmt --json -` / `globe lint --json -`（標準入力 → 標準出力の JSON） | Rust 以外のアプリ（子プロセス） |

CLI の契約（`globe-mode-cli`）は次のとおり。

```text
echo '<Modelica>' | globe fmt --json - [--indent 2] [--width 80] [--no-insert-origin]
→ {"ok": true, "text": "<整形後>", "error": null}            終了コード 0
→ {"ok": false, "text": null, "error": "<理由> (byte N)"}     終了コード 1（文法が壊れている。入力は触らない）

echo '<Modelica>' | globe lint --json - [--disable <rule>]...
→ {"messages": [{"file": "<stdin>", "rule": "line-too-long", "line": 5, "column": 81, "message": "…"}]}
   終了コード 0（0 件）/ 1（1 件以上）
```

- 標準入力は `-` を明示する（`globe fmt --json -`）。`--json` だけでパスも `-` も無ければ、使い方を出して終了コード 2（S209。S199 までは `--json` のパスなしだけ標準入力だった）。
- バイナリの場所は環境変数 `GLOBE_BIN`。無ければ PATH の `globe`。手元では `cargo build -p globe-mode-cli` の `target/debug/globe`。
- 本文は UTF-8。行番号・桁は 1 始まり、桁は文字単位。
- CLI を呼ぶ 6 つのアプリ（FastAPI・Astro・Phoenix・Gleam・Streamlit・marimo）は lint に `--disable connect-type-mismatch` を常に付ける（#73）。CLI の lint は既定で connect の型検査（Workspace の構文解析）も回し、1 MiB の入力で 11.8 s・RSS 2.6 GB になる（付けると 0.6 s・229 MB）。Rust の 4 アプリは `fmt::lint` だけを呼ぶので、もともと出さない。

## 2. 画面（全アプリ共通。日本語、外部 CDN なし）

1 ページだけ。

| 要素 | 中身 |
| --- | --- |
| 入力 | `textarea`（名前 `source`）と、`.mo` ファイルを選ぶ `input type=file`（選んだら textarea に読み込む） |
| 設定 | インデント（2 か 4、既定 2）、`origin = {0, 0}` を足す（チェック、既定オン） |
| ボタン | 「整形」「lint」 |
| 出力 | 整形後の本文（読み取り専用の textarea。「入力へ戻す」ボタンで入力側に書き戻せる）、lint の表（rule / line / column / message）、エラー（赤字） |

例題は `src/Rust/mod/globe-mode-fmt/tests/data/objects_before.mo`（整形後は同じ場所の `objects_after.mo`）。

### 2.1 配色の変数の正・テーマの切り替え・フレームワークの表示（S388）

- **配色の変数の正は `src/Svelte/src/theme.css`**（S152）。画面を持つアプリはどれも、同じ名前と値の変数（`--bg`・`--fg`・`--muted`・`--border`・`--line`・`--hover`・`--accent`・`--err`）を自分の画面に写して持つ。共有のビルドの仕組みは足さない（各アプリは独立したプロジェクトのため）。値を変えるときは、Svelte の `theme.css` を先に変え、同じコミットで次の写しを揃える: HTML の 8 画面（Rust の 4 種の `src/index.html`、`fastapi_fmt/static/index.html`、`phoenix_fmt/priv/index.html`、`wisp_fmt/src/wisp_fmt/page.gleam`、`Astro/fmt/src/pages/index.astro`）と Leptos・Dioxus の `style.css`。
- **テーマは 明 / 暗 / OS に合わせる の 3 択**。既定は OS に合わせる（`prefers-color-scheme`）。手動の選択は `<html data-theme="light|dark">` と `localStorage` の `globe-mode.theme` に残し、読めない・壊れた値なら OS に合わせる。HTML の 8 画面は右下の帯の `select#gm-theme`（`aria-label="テーマ"`）、Svelte はツールバーの「テーマ」の select、Leptos・Dioxus は「テーマ」のボタン（押すごとに auto → light → dark）。
- フレームワーク側に明暗の仕組みがあるものはそれに乗る: Streamlit は右上のメニューの Settings → Theme（既定は OS に合わせる）、marimo は利用者の設定画面の明・暗（`pyproject.toml` には書かない。marimo の設定は 利用者 < pyproject < ノートブックの PEP 723 < 環境変数 < CLI の順に強く、`[tool.marimo.display] theme` を書くと利用者の選択が効かなくなる。既定は light で、OS に合わせるには利用者が設定画面で System を選ぶ。S390）。VS Code の側のパネルは VS Code のテーマ（`--vscode-*` の変数と既定の文字色）に従い、アイコン・Diagram の地だけは白のまま（Modelica の色が白地を前提にしているため）。anywidget のプロットは軸の文字にノートブックの文字色を使う。
- **右下にフレームワークの名前**（帯の `.gm-fw`。`title` にも名前）。アイコンは、利用条件が確かめられた 4 つだけ公式のロゴにし（S398。Svelte と WebAssembly は Svelte の UI、Astro は Astro の画面、Streamlit は Streamlit の画面）、残りは頭文字か四角の自作の inline SVG のまま（条件は [research/framework-logos-2026-12-03.md](research/framework-logos-2026-12-03.md)。S388 の調べは [12-02](research/framework-logos-2026-12-02.md)）。表示の名前は `title` と `aria-label` に「Built with …」と書く（「Powered by」「公式」とは書かない）。版はビルド時に分かるものだけ出す（Svelte は `svelte/package.json`、Astro は `Astro.generator`、Streamlit・marimo は `__version__`。Rust のアプリは crate の版を読む仕組みが無いので出さない）。
- **公式ロゴの置き場は 1 か所**: `src/Svelte/src/assets/logos/`（出典 URL・取得日・SHA256・条件は同じフォルダの `README.md` と [licenses.md](licenses.md) の「ロゴ・商標」）。**改変しない**。写しは次の 2 か所だけ（Astro の `index.astro` に `astro-logo-on-light.svg`・`astro-logo-on-dark.svg` をそのまま inline し、明暗で切り替える。Streamlit の `fmt_app.py` に `streamlit-mark-color.svg` を改行・字下げを除いて入れ、根の width・height だけ 26×14 にする）。Svelte の `FrameworkBadge.svelte` は `import` で読む。`src/Svelte/tests/test_logos.py`（`mise run ui:check` に入れた）が SHA256・明暗の背景に対する色（3:1 以上）・写しの一致を確かめる。1 つ 10 KB を超えるロゴは HTML に inline しない。Astro の条件は「アプリのアイコンにしない」なので favicon・Desktop のアイコンには使わない。Tauri はロゴを使えない（CC-BY-NC-ND と、許諾が要る）ので文字のまま。
- **手元だけの公式ロゴ（S400）**: 利用条件を確かめていない Tauri・Leptos・Rocket・Loco・FastAPI・Phoenix・Gleam・marimo のロゴは、`mise run logos:fetch` が `data/logos/`（gitignore 済み）に取得したときだけ右下の自作のアイコンと入れ替わる（[licenses.md](licenses.md) の 5.1）。HTML のウェブアプリ（Rocket・Loco・FastAPI・Phoenix・Gleam）は、`.gm-fw` の自作の svg の直後に `<img class='gm-logo' src='/gm-logo.svg' hidden onload=…>` を置き、サーバが `GET /gm-logo.svg` で `$GLOBE_LOGOS_DIR`（既定はリポジトリの `data/logos`）の `<名前>.svg` を `image/svg+xml`・`nosniff`・`Content-Security-Policy: default-src 'none'; sandbox` で返す（無ければ 404。名前はアプリごとに固定で、利用者の入力からパスを作らない）。読み込めたら img が出て svg が消える（白い下地。Rocket のロゴは白字なので暗い下地）。axum・actix-web は取得できるロゴが無く、そのまま。Leptos は `mise run leptos:build` が `dist/gm-logo.svg` と `local-logo.js`（`dist/main.js` の末尾に足す）をロゴがあるときだけ置く（CI の dist には無く、404 の要求も出ない。Dioxus は無し）。marimo は `globe_cli.local_logo_uri` が data URI にして `<img>` に入れる。各アプリのテストは「無ければ 404（または None）・あれば SVG」を確かめる。
- 本文のコントラスト比は明暗とも 4.5 以上（明 `#1b1b1b` / `#fff` で 17.2、暗 `#e6edf3` / `#0d1117` で 16.0。右下の帯の `--muted` は明 7.5・暗 7.7、ボタンの `--bg` / `--accent` は明 5.2・暗 7.5、誤りの `--err` は明 7.3・暗 7.6）。

## 3. HTTP API（サーバのあるアプリ共通）

| 要求 | 本文（JSON） | 応答（JSON） |
| --- | --- | --- |
| `POST /api/format` | `{"text": "...", "indent": 2, "width": 80, "insert_origin": true}`（text 以外は省略可） | `{"ok": true, "text": "...", "error": null}` または `{"ok": false, "text": null, "error": "..."}`。HTTP は常に 200 |
| `POST /api/lint` | `{"text": "...", "disable": ["line-too-long"]}`（disable は省略可） | `{"messages": [{"rule": "...", "line": 1, "column": 1, "message": "..."}]}` |
| `GET /` | | 上の画面（HTML） |
| `GET /healthz` | | `{"ok": true}` |

Streamlit・marimo のようにサーバの API を持たないものは、画面だけを同じ機能で作る。

実装で決めた細部（S053）: `indent` は 0〜16、`width` は 1〜1000（S383）の外なら `ok: false`（HTTP 200）。本文が JSON でない・`text` が無いときはフレームワークの 4xx（400 / 422）。lint の応答は CLI の `file` 欄を落とす。認証・CORS は無い。

### 3.1 入力の守り（S215。CLI を子プロセスで呼ぶ 6 種）

信用できない本文がネットワークから来るので、次の 3 つを守る。

| 項目 | 決めた値 | 超えたとき |
| --- | --- | --- |
| 本文の上限 | 1 MiB（1048576 バイト） | HTTP 413。画面だけのアプリ（Streamlit・marimo）は画面にエラーを出して `globe` を呼ばない |
| `globe` の時間切れ | 10 秒（環境変数 `GLOBE_TIMEOUT_MS` で変える。試験が使う） | 子を kill して 5xx（FastAPI は 504、ほかは「`globe` を実行できない」と同じ扱い）。画面だけのアプリはエラー |
| 一時ファイル | 使うなら排他（`O_EXCL`）で作り、`finally` 相当で必ず消す。使わないのが望ましい | Phoenix と Gleam だけが使う（標準入力を閉じられないため） |

`indent` は 0〜16、`width` は 1〜1000（S383。Phoenix・Gleam は前から）、`disable` の規則名は `^[a-z][a-z-]*$`（外れたら 4xx。Gleam の整形だけは §3 のとおり HTTP 200 の `ok: false`）。Rust の 4 種（`globe-mode-fmt` を直接呼ぶ）は `indent` と同じく HTTP 200 の `ok: false`。`Content-Length` が整数でなければ 400（FastAPI。S383）。

S394（#172）で 8 実装をそろえた細部（契約に書いていなかった点。多数派と安全な側に決めた）。

- **`disable` に形は正しいが知らない規則名**（`no-such-rule`、コード `GM-L0001` も）は HTTP 400 と `{"error": "…"}`。Rust の 4 種は `globe_mode_fmt::rule_name` が名前そのものに一致しなければ断る。CLI 経由の 4 種（FastAPI・Astro・Phoenix・Gleam）は `globe lint` の終了コード 2（`--disable の … は知らない規則`）を 400 にする（500 にしない。規則を足しても各アプリの一覧を直さなくてよい）。以前は Rust の 4 種が黙って無視して 200、FastAPI は 500 だった。
- **本文の上限は 8 実装とも 1 MiB で 413**。axum・loco は `DefaultBodyLimit::max(1 << 20)`（loco の `limit_payload` の既定は 2 MB）、actix は `JsonConfig::limit(1 << 20)`（既定は 2 MiB）、Rocket は JSON の既定が 1 MiB。試験は 4 種とも `text` が 1 MiB の本文で `/api/format`・`/api/lint` が 413 になることを確かめる。

## 4. 置き場と約束

| 言語 | フレームワーク | 場所 | エンジン |
| --- | --- | --- | --- |
| Rust | axum | `src/Rust/apps/web-axum/` | crate |
| Rust | actix-web | `src/Rust/apps/web-actix/` | crate |
| Rust | Rocket | `src/Rust/apps/web-rocket/` | crate |
| Rust | loco | `src/Rust/apps/web-loco/`（`default-features = false`、DB なし。推移的依存に MPL-2.0 などがあり、ルートの `deny.toml` では通らない。[licenses.md](licenses.md)） | crate |
| Elixir | Phoenix | `src/Elixir/phoenix_fmt/` | CLI |
| Gleam | wisp + mist | `src/Gleam/wisp_fmt/` | CLI |
| Python | Streamlit | `src/Python/streamlit/`（独自の `pyproject.toml`。ルートの依存に streamlit は無い） | CLI |
| Python | marimo | `src/Python/marimo/`（ルートの依存の marimo を使う） | CLI |
| Python | FastAPI（検査は httpx） | `src/Python/fastapi_fmt/` | CLI |
| TypeScript | Astro（API ルート） | `src/Astro/fmt/` | CLI |

すべて S053 で作った。各アプリの検査は README のとおりで、`GLOBE_BIN` に `target/debug/globe` を渡す。画面はブラウザで操作していない（HTML の配信と API を curl と各フレームワークのテストクライアントで確かめた）。

提案（未着手）: Go `net/http`（標準ライブラリだけ）、Deno + Hono、Julia Oxygen.jl、Zig zap。Svelte の IDE 本体の整形ボタンは作ってある（S053）。

- **自分のディレクトリの外を変えない。** 共有ファイル（`Cargo.toml`、`pyproject.toml`、`uv.lock`、`mise.toml`、`doc/licenses.md`）は触らない。ライセンスの行は各アプリの README に書き、あとでまとめて `doc/licenses.md` に写す。
- Rust のアプリは**独立した workspace**（`Cargo.toml` に空の `[workspace]`）にし、ルートの workspace には入れない（CI と cargo deny の対象を増やさない）。`.cargo/config.toml` で `target-dir = "../../../../target"` にしてビルド物を共有する。`globe-mode-fmt` は `path = "../../mod/globe-mode-fmt"`。
- 依存は **MIT / Apache-2.0 / BSD** だけ（[licenses.md](licenses.md)）。ロックファイルはコミットする。
- **advisory は CI の `web` ジョブが 4 つのウェブアプリで回す**（S397）: `cargo deny --config ../web-deny.toml check advisories`。設定は 4 つで共有の `src/Rust/apps/web-deny.toml`（advisories だけ。ライセンスは上の方針で見ていて、loco は MPL-2.0 などがありルートの `deny.toml` を当てられない）。無視するのは保守終了で直せる版が無いものだけで、ID ごとに理由と外す条件を書く（今は `chrono`＝RUSTSEC-2026-0543 と `unsafe-libyaml`＝RUSTSEC-2024-0449、どれも web-loco の loco-rs 経由）。上流が替えたら外す。Cargo.lock は、`cargo deny` が出した直る版へ `cargo update -p <crate> --precise <版>` で最小に上げる。
- 各アプリに `README.md`（起動手順、検査の手順、依存の表: 名前 / 版 / ライセンス / 出典 URL / 確認日）と、API を 1 往復する検査を 1 本置く。
- 画面は外部 CDN を使わない。JS は素の `fetch` でよい。
- メモリが少ない（RAM 3 GB）ので、Rust のビルドは `CARGO_BUILD_JOBS=2`、重いものは順番に回す。

## 5. 起動コマンドの一覧

S060 で足した。先に `globe` を作り、Rust 以外のアプリに場所を渡す（Rust の 4 つは crate を直接使うので要らない）。

```bash
cargo build -p globe-mode-cli                 # リポジトリのルートで
export GLOBE_BIN=$PWD/target/debug/globe      # 省くと PATH の globe
```

どれも独立したプロジェクトなので、そのディレクトリに入ってから起動する。止めるのは Ctrl+C（Phoenix は 2 回）。

| アプリ | 場所 | 初回だけ | 起動 | 開く URL |
| --- | --- | --- | --- | --- |
| axum | `src/Rust/apps/web-axum` | | `PORT=8080 cargo run` | <http://127.0.0.1:8080> |
| actix-web | `src/Rust/apps/web-actix` | | `PORT=8080 cargo run` | <http://127.0.0.1:8080> |
| Rocket | `src/Rust/apps/web-rocket` | | `cargo run`（ポートは `ROCKET_PORT`） | <http://127.0.0.1:8000> |
| loco | `src/Rust/apps/web-loco` | | `CARGO_BUILD_JOBS=2 cargo run`（ポートは `config/development.yaml`） | <http://127.0.0.1:8080> |
| Phoenix | `src/Elixir/phoenix_fmt` | `mise exec -- mix deps.get` | `mise exec -- mix phx.server`（ポートは `PORT`） | <http://localhost:4000> |
| Gleam wisp | `src/Gleam/wisp_fmt` | （`gleam run` が依存を取る） | `PORT=8080 mise exec -- gleam run` | <http://localhost:8080> |
| Streamlit | `src/Python/streamlit` | `uv sync` | `uv run streamlit run fmt_app.py` | 起動時に表示される URL |
| marimo | リポジトリのルート | | `uv run marimo run src/Python/marimo/fmt_app.py` | 起動時に表示される URL |
| FastAPI | `src/Python/fastapi_fmt` | `uv sync` | `uv run uvicorn app:app --port 8080` | <http://127.0.0.1:8080> |
| Astro | `src/Astro/fmt` | `mise exec -- pnpm install` | `mise exec -- pnpm dev` | <http://localhost:4321> |

- 初回の欄が空のものは、起動のときに依存を取る（cargo、uv run）。Phoenix は `mix deps.get` を飛ばすと「the dependency is not available」で止まる。
- 8080 を使うものは 1 つずつ起動するか、`PORT` を変える。
- サーバのある 8 つは、画面を使わずに確かめられる（ポートは上の表）。

```bash
curl -s localhost:8080/healthz
curl -s -H 'content-type: application/json' \
  -d '{"text":"model A Real x(start=1); end A;"}' localhost:8080/api/format
```

## 6. 統合のレビュー画面（S389）

この 10 実装と Svelte・Leptos・Dioxus の起動のコマンドと既定の URL は、`src/Astro/review` の「各アプリ」の画面（`src/lib/apps.ts`）にも並べてある（localhost が応答していれば iframe で開く）。同じ画面で UI の見た目の案（`doc/design/variants/`）を見比べて採点する。起動と使い方は [src/Astro/review/README.md](../src/Astro/review/README.md)、決めた理由は [ADR-0042](adr/0042-review-ui-astro-islands.md)。
