# S396 `url-advisory`

| | |
| --- | --- |
| 日付 | 2026-12-03 |
| ブランチ | `feature/s396-url-advisory` |
| worktree | `.git-worktree/s396-url-advisory` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S396-url-advisory/` |
| セッション記録 | `log/sessions/<日付>-<セッションID>.md`（finish-session でコピー） |

## 依頼

RUSTSEC-2026-0592（`url` 2.5.8 以下）を、S388 が上げた Leptos・Dioxus 以外の Cargo.lock でも上げる（ユーザーが 2026-12-03 に承認）。cargo deny の掛かり方を確かめ、Desktop だけでも CI で掛ける。

## 決めたこと

- advisory: <https://rustsec.org/advisories/RUSTSEC-2026-0592.html>（確認日 2026-12-03）。`Url::origin()` が入れ子の `blob:` で再帰しスタックあふれ。影響 2.5.8 以下、直った版 2.5.9 以降。2.5.9 で足りる。
- Cargo.lock は 8 本。2.5.8 だったのは Desktop・web-actix・web-loco の 3 本（ほかは 2.5.9 か `url` が無い）。`cargo update -p url --precise 2.5.9`。巻き込まれた `form_urlencoded` 1.2.3 は残した。Desktop で動いた `cssparser-macros` の `syn`（3.0.9 → 2.0.119）は手で戻した。
- 別の advisory のうち patch で直る `cookie` 0.18.3（RUSTSEC-2026-0594）だけ、Desktop・web-loco・web-rocket で一緒に上げた。
- 残した advisory: web-actix の `actix-http` 3.20.0（6 件、3.21.3 以上＝minor）・`actix-web` 4.18.1（4.18.2）、web-loco の `lettre` 0.11.23（6 件、0.11.24 以上）と `chrono`・`chrono-tz`・`unsafe-libyaml` の保守終了。直さず報告。
- CI: `ci.yml` の `desktop` ジョブに `cargo deny ... check` を 1 step（既存の `desktop/deny.toml` を共有）。web アプリは専用の設定が要るので見送り。

## やったこと

3 本＋web-rocket の Cargo.lock、`.github/workflows/ci.yml`、CHANGELOG（依存）、roadmap、セッション文書、索引。

## 検証

- `cargo deny` Desktop（全部）: advisories・bans・licenses・sources ok。Leptos・Dioxus: advisories ok。web-axum: ok。web-actix・web-loco・web-rocket（ルートの deny.toml を当てた）: 上の残した分。web-rocket は cookie を上げたあとの再確認で advisories ok。
- `cargo test --locked`: web-actix（5）・web-rocket（8）・web-loco（6）通過。Desktop は手元に WebKitGTK が無いので CI の `desktop` ジョブと `desktop.yml` で確かめる。
- ルートの workspace: Rust のコードも Cargo.lock も変えていないので、`mise run check` の全体は回さず `cargo deny check`（advisories・bans・licenses・sources ok）と `uv sync --locked`（通過）だけ回した。
- `check_docs.py`: スライド全件 OK、リンク 6205 件中の切れ 0 件。`render_slides.py`: S396 のデッキ 1 件・問題 0 件（`mise run docs:check` は全 387 件の描画が 30 分以上かかったので止め、S396 だけ描画）。
- `desktop.yml`（feature ブランチ、run 46935651237）: ubuntu（.deb、deny・fmt・clippy・試験を含む）・Windows（.msi）・macOS（.dmg）・ui の 4 ジョブすべて成功。bundle は作れた。
- セッション記録は、サブエージェントの記録が呼び出し元の記録に含まれるので、コピーしていない。

## 残したこと

- web-actix・web-loco の別の advisory（ユーザーの判断）。
