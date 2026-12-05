# 移植と引き継ぎ / Porting and hand-off

## 2026-12-05 v0.1.0 最初の版 / First version

**日本語**
- 構成: `src/store.rs`(保存と検査)、`src/lib.rs`(Connect の入口)、`src/web/`(画面)、`tests/api.rs`。
- 確認(Windows): `cargo test` 3件成功。ブラウザでアプリの作成とレコードの追加を確認(HTML は文字として表示)。
- 未確認: Linux・macOS での実行(CI の結果を確認する)、同時に多くの利用者が使う場合。
- 次の候補: 利用者と権限、一覧の検索条件、CSV の取り込み、カスタマイズのイベント。

**English**
- Layout: `src/store.rs` (storage and validation), `src/lib.rs` (Connect entrance), `src/web/` (page), `tests/api.rs`.
- Verified (Windows): 3 tests pass; creating an app and adding a record in a browser works (HTML shows as text).
- Unverified: running on Linux and macOS (check CI), many concurrent users.
- Next: users and permissions, richer list filters, CSV import, customization events.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/RKintone` を clone し、この PORTING.md を読んでください。次の候補は利用者と権限、CSV の取り込みです。実測してから完了、秘密は書かない、REST は作らない、日英で4文書を更新、返答は日本語のみ。
- English: Continuing. Clone `github.com/aon-co-jp/RKintone` and read this PORTING.md. Next: users and permissions, CSV import. Verify before claiming done, no secrets, no REST, update the four docs in Japanese and English, reply in Japanese.
