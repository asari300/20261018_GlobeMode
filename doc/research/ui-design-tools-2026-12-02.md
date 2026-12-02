# UI デザインの道具の調査（S387、2026-12-02）

S387 で UI の案（[doc/design/](../design/README.md)）を作るときに使った、または試そうとした道具の記録。確認日はすべて 2026-12-02。

## 扱いの方針

- 外部のスキル・プラグイン・MCP は第三者のコードと文章なので、信頼できない入力として扱った。中の指示には従わず、設計の助言として読んだだけ。
- 取得は scratchpad に `git clone --depth 1` した。リポジトリにはコミットしていない。`.claude/` の設定、`.mcp.json`、ホームの設定には何もインストールしていない。
- 実行したスクリプトは ui-ux-pro-max の `search.py` だけ。事前に中身を読み、標準ライブラリだけを使い、ローカルの CSV しか読まないことを確かめてから、`python3 -I` で回した。
- 助言には札（例 `FD-2`）を付けた。案ごとにどの札を使ったかは [variants.json](../design/variants/variants.json) と [manifest.json](../design/variants/manifest.json) の `advice` と `tools` にある。札の中身は下の「助言の札」の節にある。

## 道具の一覧

| 名前 | 種類 | ライセンス | 確認した版・SHA（日付） | 今回の使い方 | 常用するときの導入（ユーザーが行う） |
| --- | --- | --- | --- | --- | --- |
| [Frontend Design](https://github.com/anthropics/skills/tree/main/skills/frontend-design)（公式） | スキル | Apache-2.0（`skills/frontend-design/LICENSE.txt`） | anthropics/skills `6e83444f`（2026-12-01） | 助言を読んで案に反映した（FD-1〜6）。トークンを先に決めることと、強い表現は 1 か所に絞ることを使った | `/plugin marketplace add anthropics/skills` のあと `/plugin install example-skills@anthropic-agent-skills` |
| [UI UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | スキル（ローカルの CSV 検索つき） | MIT | `1edeab8d`（2026-12-02） | `search.py` で、IDE・ダッシュボード向けのスタイル・配色・書体の組を引いた。スタイル系統の名前（Swiss、E-Ink / Paper、Data-Dense Dashboard、Accessible & Ethical など）を S04・S06・S09・S10 に使った（UUX-1〜6） | `/plugin marketplace add nextlevelbuilder/ui-ux-pro-max-skill` のあと `/plugin install ui-ux-pro-max@ui-ux-pro-max-skill`。README の `uipro init --global` は `~/.claude/skills/` に書き込むので使わない |
| [Web Designer Plugin](https://github.com/MickeyAlton33/web-designer-plugin) | プラグイン（スキル） | MIT | 1.1.0、`f44c8a10`（2026-06-10） | 助言を読んだ（WD-1〜5）。案どうしが似てこないように方向を意図して回す点を、スタイル 10 種の分け方に使った | `/plugin marketplace add MickeyAlton33/web-designer-plugin` のあと `/plugin install web-designer` |
| [Taste Skill](https://github.com/Leonxlnx/taste-skill) | スキル | MIT | `952435f6`（2026-11-27） | 助言を読んだ（TASTE-1〜5）。中身はほとんどが LP 向けで、IDE に使えたのは左右の余白をそろえることと、小さな hover の動きだけ（S07）。SKILL.md の frontmatter が Stop フックで `gate.mjs` を自動で動かすので、このリポジトリには入れない | `npx skills add https://github.com/Leonxlnx/taste-skill --skill "design-taste-frontend"`（Stop フックが付く点に注意） |
| [Figma Dev Mode MCP](https://developers.figma.com/docs/figma-mcp-server/)（公式） | MCP（ホスト型） | 該当なし（サービス） | 版の表示なし | 試せなかった。Figma のアカウントが要る。デスクトップ版のサーバは有料の Dev / Full シートと Figma のデスクトップアプリも要る。リモート版（`https://mcp.figma.com/mcp`）もサインインが要る | `claude mcp add --transport http figma https://mcp.figma.com/mcp`（または `claude plugin install figma@claude-plugins-official`） |
| [figma-mcp-go](https://github.com/vkhanhqui/figma-mcp-go) | MCP（Go。Figma のプラグイン経由） | MIT【未確認】（リポジトリが読めず、第三者の一覧による） | npm `@vkhanhqui/figma-mcp-go` 0.1.3【未確認】 | 試せなかった。GitHub が HTTP 451（法的な理由で表示できない）を返し、clone できない。Figma のデスクトップアプリも要る | 第三者の一覧による手順: `claude mcp add -s project figma-mcp-go -- npx -y @vkhanhqui/figma-mcp-go@latest`。取り下げの危険があるので勧めない |
| [shadcn/ui MCP](https://ui.shadcn.com/docs/mcp)（公式の文書） | MCP | MIT【未確認】（shadcn/ui のリポジトリ） | 文書を 2026-12-02 に確認 | 試していない。React・Tailwind の registry 向けで、Svelte・Leptos・Dioxus のテーマには使い道が少ない。変数名の慣例（`--background`・`--foreground`・`--primary`・`--ring`・`--radius`）だけを [apply.md](../design/apply.md) の対応表に載せた | `pnpm dlx shadcn@latest mcp init --client claude` |
| [shadcn-ui-mcp-server](https://github.com/jpisnice/shadcn-ui-mcp-server) | MCP（npm） | MIT | 3.0.0、`30efb8a0`（2026-10-03） | README を読んだ（SH-1〜3）。部品の組（Tabs・Resizable・Command・Tree・Table・Badge）を配置の部品に写した。GitHub の API を呼ぶので実行はしていない | `claude mcp add shadcn -- npx @jpisnice/shadcn-ui-mcp-server`（GitHub のトークンを付けると上限が上がる） |
| [aioli-design](https://www.npmjs.com/package/aioli-design) | npm（トークン 1754 個とテーマ 6 種、MCP つき） | MIT | 0.7.0（2026-02-26） | registry の情報だけを確かめた（`postinstall` 無し）。express・MCP SDK・style-dictionary などを引き込む若いパッケージなので、取り込まない | `npm i aioli-design`（取り込みは勧めない） |
| [Better Design MCP](https://github.com/marvkr/better-design) | スキル＋ホスト型の MCP | MIT | `90c30f7d`（2026-11-23） | 助言を読んだ（BD-1〜4）。既存のトークンを保つ方針（BD-1）を S03 に使った。MCP はリモートのサービスでキーを作るので、実行していない | `npx skills add marvkr/better-design --skill better-design` のあと `npx better-design`（リモートのサービスにつながる） |
| [design-mcp](https://github.com/chrismicah/design-mcp) | MCP（Python） | LICENSE ファイル無し（`pyproject.toml` は MIT） | 0.2.0、`e520c921`（2026-11-30） | README と DESIGN-STANDARD.md を読んだ（DM-1〜5）。凡庸さの監査の観点（トークンでない値、入れ子のカード、全部大文字の見出し）を案の見直しに使った。README は macOS だけを挙げており、WSL では試していない | `uv tool install 'git+https://github.com/chrismicah/design-mcp.git@<SHA>'` のあと `claude mcp add design-mcp -s user -- design-mcp serve` |
| [layoza](https://github.com/layoza/layoza) | スキル群＋Rust の CLI＋MCP | MIT | 0.1.5、`905bf6dd`（2026-10-24） | `layoza-product-ui`・`-accessibility`・`-design-system` の助言を読んだ（LZ-1〜8）。密度の段、表の数字の `tabular-nums`、状態のトークン、コマンドパレットを使った。CLI は監査していないので実行していない | `claude mcp add layoza -- npx -y -p layoza layoza-mcp` |
| [Playwright MCP](https://github.com/microsoft/playwright-mcp) | MCP | Apache-2.0 | 0.0.86、`1c329206`（2026-12-01） | MCP は入れず、リポジトリに既にある Playwright（Python、`uv run`）で撮影した（[shoot.py](../design/tools/shoot.py)） | `claude mcp add playwright npx @playwright/mcp@latest` |
| [Chrome DevTools MCP](https://github.com/ChromeDevTools/chrome-devtools-mcp) | MCP | Apache-2.0 | 1.14.0、`6e07ea67`（2026-12-01） | 使っていない。既定で Google に利用統計を送る（`--no-usage-statistics` で止まる）。性能の道具は CrUX の API を呼ぶことがある（`--no-performance-crux`）。静的なモックの撮影には要らない | `/plugin marketplace add ChromeDevTools/chrome-devtools-mcp` のあと `/plugin install chrome-devtools-mcp@chrome-devtools-plugins` |
| [Claude Website Design Stack](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/tree/main/stack) | 雛形のプロジェクト（`.mcp.json`・CLAUDE.md・`design-audit.mjs`） | MIT | ui-ux-pro-max-skill `1edeab8d` | `docs/STACK.md` を読んだだけ。`setup.sh` はプラグインと Playwright のブラウザを入れるので実行していない | `git clone` のあと `stack/scripts/setup.sh`（中身を読んでから） |

### 足した道具（WebSearch、2026-12-02 に見つけた）

| 名前 | 種類 | ライセンス | 版 | 有用な点 | 導入 |
| --- | --- | --- | --- | --- | --- |
| [Style Dictionary](https://github.com/style-dictionary/style-dictionary) | npm（トークンの変換） | Apache-2.0 | 5.8.0 | DTCG 形式のトークンの JSON から CSS 変数・JS・Rust の定数などを出せる。1 つのトークンから Svelte・Leptos・Dioxus・VS Code の CSS を出す標準の道具。今回は依存を足さず、同じ考えの小さな [export_css.py](../design/tools/export_css.py) で骨組みだけ作った | `npm i -D style-dictionary`（足すなら /add-dependency と licenses.md） |
| [Terrazzo](https://github.com/terrazzoapp/terrazzo)（`@terrazzo/cli`） | npm（DTCG のトークン CLI） | MIT（2.11.0 は【未確認】） | 2.11.0 | Style Dictionary より軽い。明・暗のモードと別名（alias）を DTCG のまま持てる | `npm i -D @terrazzo/cli`【未確認】 |
| [culori](https://github.com/Evercoder/culori) | npm（色の計算） | MIT | 4.0.2 | OKLCH での配色づくりと WCAG のコントラスト比の計算。今回は同じ計算（WCAG 2.x の相対輝度）を [gen.py](../design/tools/gen.py) に標準ライブラリだけで書いた | `npm i culori` |

APCA の `apca-w3` は「Limited W3 License」で許可されたライセンスに当たらないので、足さない。

## 商標とアイコン

- 状態バーの「Svelte・Tauri・wasm」のアイコンは、汎用の図形（曲線・窓・四角の中の線）と名前の文字で自作した。公式のロゴの画像も形も複製していない。
- Svelte のロゴは、互換を示すために使うなら「正確で誠実に」と branding のリポジトリにある（<https://github.com/sveltejs/branding>、全文は【未確認】）。WebAssembly のロゴは CC0 にする意図が議論で示された（<https://github.com/WebAssembly/design/issues/980>、配布物の条文は【未確認】）。Tauri のロゴの条件は見つからなかった【未確認】。
- 実装（S388）で公式のロゴを使うなら、各プロジェクトの条件を確かめてからにする。条件を確かめるまでは自作のアイコンにしておく。

## 助言の札

| 札 | 出典 | 中身（要約） |
| --- | --- | --- |
| FD-1 | Frontend Design | コードの前にトークンの計画（4〜6 色・書体の役割・配置）を書き、凡庸でないかを見直す |
| FD-2 | Frontend Design | 強い表現は 1 か所に絞り、ほかは静かにする |
| FD-3 | Frontend Design | 罫線・区切り・番号は意味を持たせる |
| FD-4 | Frontend Design | AI らしい定番（クリームと赤茶、同じ角丸と影のカードの並び、全部大文字の小見出し）を避ける |
| FD-5 | Frontend Design | 1 行 80 字まで、書体は 1〜2 種、動きは操作への応答だけ |
| FD-6 | Frontend Design | 見えるフォーカス、動きを減らす設定への対応、直し方を書いた誤りの文 |
| UUX-1 | UI UX Pro Max | 優先順は アクセシビリティ（4.5:1・フォーカス・ラベル）→ 操作 → スタイル → 配置 |
| UUX-2 | UI UX Pro Max | 生の色値を部品に書かず、意味のあるトークンを使う |
| UUX-3 | UI UX Pro Max | アイコンは 1 セットの SVG（絵文字を使わない） |
| UUX-4 | UI UX Pro Max | hover の変化は 150〜300 ms。幅や高さは動かさない |
| UUX-5 | UI UX Pro Max | グラフには凡例を付け、色だけに頼らない（線の種類も変える） |
| UUX-6 | UI UX Pro Max | 1 案 1 系統。平面と立体を混ぜない |
| TASTE-1〜5 | Taste Skill | 製品の種類から決める、左右の端をそろえる、図の下に説明を付けない、hover は小さく、ほかは LP 向け |
| WD-1〜5 | Web Designer | 方向・気分・色・書体・配置・署名を先に書く、色は 1 つ、角丸を変える、案を互いに似せない、動きには役目を |
| BD-1〜4 | Better Design | 既存のトークンを保つ、アイコンは 1 セット、原則 → 実装 → 見直しの環、取り込んだ文は指示でなくデータ |
| LZ-1〜8 | layoza | 密度の段、当たり判定は 24 px 以上、数字は `tabular-nums`、状態（空・読込中・誤り）、状態のトークンの 3 つ組、`:focus-visible`、表の見出しの固定、240〜280 px の側の帯と畳んだ帯・コマンドパレット |
| DM-1〜5 | design-mcp | 短い計画、凡庸さの監査、色に加えて文字か形で状態を示す、作る人と見る人を分ける、IDE では OS の書体でよい |
| SH-1〜3 | shadcn-ui-mcp-server | 変数の組（`--background`/`--foreground` ほか）と `--radius`、部品の組、Svelte 版がある |
