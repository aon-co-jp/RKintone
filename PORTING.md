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

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RS-JSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RS-JSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.

## CSV と読み取り専用トークン / CSV and a read-only token

**日本語**: `rkintone.Records/Import`(`{"app":1,"csv":"title,price\nA,1\n"}`、1行目は項目コード。1行でも誤りがあれば何も登録しません。本文は 64 KiB まで)と `rkintone.Records/Export`(`{"app":1}`)。書き出しでは、`=`・`+`・`-`・`@` で始まる文字の項目の前に `'` を付けます(表計算ソフトで式にならないようにするため。読み込み直すと `'` が残ります)。`RKINTONE_READ_TOKEN` は読むだけの呼び出しに使えます(`RKINTONE_TOKEN` も必要)。利用者ごとの権限はまだありません。

**English**: `rkintone.Records/Import` (the first line holds field codes; nothing is added if any row is invalid; 64 KiB body) and `rkintone.Records/Export`. Export prefixes `'` to text values starting with `=`, `+`, `-` or `@` so spreadsheets do not run them as formulas (the `'` stays when re-imported). `RKINTONE_READ_TOKEN` allows read-only calls (requires `RKINTONE_TOKEN`). There are still no per-user permissions.

## 2026-12-05 RKintone: 画面から CSV を保存・読み込み / CSV download and import from the web page

**日本語**
- RKintone の画面に「CSV を保存」と「CSV を読み込む」を追加した。保存する CSV は表計算ソフト向けに BOM を付ける。読み込みは UTF-8 のみで、1行でも誤りがあれば何も登録しない(本文は約64KiBまで)。
- 手元のブラウザで確認: 読み込み2件、誤りの行の拒否、Shift_JIS の拒否、保存内容と BOM、CSP 違反なし。`cargo test` 4件成功。
- 未確認: 実際のファイル保存(保存の操作は試験用に差し替えて内容だけ確認)、Excel での表示。利用者ごとの権限は未実装。

**English**
- Added "Download CSV" and "Import CSV" to the RKintone web page. Downloads start with a BOM for spreadsheet software. Imports must be UTF-8 and add nothing if any row is wrong (body limit about 64 KiB).
- Checked in a local browser: two rows imported, a bad row rejected, Shift_JIS rejected, exported content and BOM, no CSP violations. `cargo test`: 4 passed.
- Not verified: an actual file save (the click was intercepted to inspect the content) and display in Excel. Per-user permissions are not implemented.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は aruaru-db の `NULL` と `SUM`、VBA の `On Error`、RKintone の利用者の権限です。本番の aruaru-db の入れ替えは利用者の許可があるまで行わないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: `NULL` and `SUM` in aruaru-db, `On Error` in VBA, per-user permissions in RKintone. Do not swap the production aruaru-db without the user's permission. Verify before claiming done, no secrets, no new REST, update README, CLAUDE, PORTING and POLICY in Japanese and English, commit, push and update the VPS. Reply in Japanese.
