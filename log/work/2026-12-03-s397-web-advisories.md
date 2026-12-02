# S397 `web-advisories`

| | |
| --- | --- |
| 日付 | 2026-12-03 |
| ブランチ | `feature/s397-web-advisories` |
| worktree | `.git-worktree/s397-web-advisories` |
| Phase | P8 |
| セッション文書 | `doc/sessions/S397-web-advisories/` |
| セッション記録 | `log/sessions/<日付>-<セッションID>.md`（finish-session でコピー） |

## 依頼

S396 で残した web-actix・web-loco の `cargo deny check advisories` の指摘を、更新で直す（ユーザーが 2026-12-03 に承認）。4 つのウェブアプリに advisories の検査を CI で掛ける。

## 決めたこと

- 各 advisory の ID・中身・直った版: <https://rustsec.org/advisories/RUSTSEC-2026-0446.html> ほか（0447・0448・0455・0552・0553・0554・0543・0555・0559・0560〜0565、RUSTSEC-2024-0449。確認日 2026-12-03。表は解説書）。
- web-actix: `actix-web` 4.18.2（2026-11-06）、`actix-http` 3.21.3（2026-11-15。最新は 3.22.2 だが、直る最小の版に止めた）。どちらも公開から 2 週間以上。Cargo.lock の差分は 2 crate の版・チェックサムだけ。
- web-loco: `lettre` 0.11.24 の更新は、`loco-rs` を 1.3.1（2026-11-06）に上げたら lettre ごと依存から消えたので入れていない。`chrono-tz`・`chrono-tz-build` も同じ。`tera` 1.x・`tokio-cron-scheduler`・`rrgen` 系も消え、Cargo.lock は約 1700 行減。API の変更は無い。`loco-rs` 1.4.0（2026-11-30）でも同じ結果だが、公開から 2 週間たっていないので 1.3.1。Cargo.toml の指定は `1.2.0` → `1.3.1`（同じ ^1 の範囲内、記録のため）。
- 外れなかった 2 件は ignore: `chrono`（RUSTSEC-2026-0543、loco-rs が直接使う）、`unsafe-libyaml`（RUSTSEC-2024-0449、`serde_yaml_ng` 0.10.0 経由）。直せる版が無い。
- `cargo update -p lettre --precise` は windows-sys を 0.61.2 → 0.59.0 に付け替える余計な差分を出したので、その版だけ Cargo.lock を手で戻した（loco-rs の更新で結局 lettre は消えたので、この手戻しは最終の差分に残っていない）。
- CI: `web` ジョブ（matrix 4 つ）に `cargo-deny` を入れて 1 step。設定は 4 つで共有の `src/Rust/apps/web-deny.toml`（advisories だけ）。

## 検証

- `cargo deny --config ../web-deny.toml check advisories`: 4 つとも ok（他のアプリで使わない ignore と、yanked の `pin-project-lite` は警告のみ）。
- 4 つの app で `cargo fmt --check`・`cargo test --locked`（actix 5・axum 2・rocket 8・loco 6 本ほか）・`cargo clippy --locked --all-targets -- -D warnings`: すべて通過。

## 残したこと

- なし（ignore 2 件は loco-rs の次の版で再確認）。
