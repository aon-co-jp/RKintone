# RKintone

**日本語** / [English](#english)

Rust で作る、自分で運用できるオープンソースの業務アプリ用データベースです。「アプリ」に項目を定義して、レコードを登録・一覧・更新・削除します。

> RKintone は独立したオープンソースです。サイボウズ株式会社の製品「kintone」とは関係がなく、公認も受けていません。kintone は同社の商標です。kintone の API やプラグインとの互換性はありません。

## できること(v0.1.0)
- アプリの作成・一覧・取得・削除、項目の型は `text`・`number`・`date`・`choice`(必須指定あり)
- レコードの追加・取得・一覧(項目の一致での絞り込み、ページ送り)・更新・削除
- 更新は `revision` を確かめ、他の人の変更を上書きしません
- 1つの JSON ファイルに保存(一時ファイル経由。壊れたファイルは上書きせず起動を中止)
- 簡単な画面(`http://127.0.0.1:8080/`)

## まだできないこと
利用者と権限、プロセス管理、ビュー、グラフ、添付ファイル、JavaScript のカスタマイズ(イベント)、プラグイン、通知、大量データ(全体で 64 MiB まで)。

## 使い方
```
cargo run --release
```
| 環境変数 | 意味 | 既定 |
|---|---|---|
| `RKINTONE_DATA` | 保存先のファイル | `rkintone.json` |
| `RKINTONE_PORT` | ポート(待ち受けは 127.0.0.1 のみ) | `8080` |
| `RKINTONE_TOKEN` | 設定すると呼び出しに `authorization: Bearer …` が必要 | なし |

## API(Connect、REST はありません)
`POST /rkintone.<Service>/<Method>`、ヘッダー `content-type: application/json` と `x-rkintone: 1`、本文は JSON(64 KiB まで)。

| 呼び出し | 本文の例 |
|---|---|
| `rkintone.Apps/Create` | `{"name":"見積","fields":[{"code":"title","label":"件名","type":"text","required":true}]}` |
| `rkintone.Apps/List` | `{}` |
| `rkintone.Apps/Get`、`Delete` | `{"app":1}` |
| `rkintone.Records/Add` | `{"app":1,"values":{"title":"A"}}` |
| `rkintone.Records/List` | `{"app":1,"field":"title","equals":"A","offset":0,"limit":100}` |
| `rkintone.Records/Get`、`Delete` | `{"app":1,"id":1}` |
| `rkintone.Records/Update` | `{"app":1,"id":1,"revision":1,"values":{"title":"B"}}`(項目全部を置き換え) |

## 安全上の注意
利用者ごとの権限はありません。外部へ公開する場合は、TLS を持つサーバーを前に置き、`RKINTONE_TOKEN` を必ず設定してください。トークンなしでは、手元の名前(127.0.0.1・localhost)以外の `Host` を拒否します。

## ライセンス
MIT または Apache-2.0。

---

<a id="english"></a>
## English

An open-source, self-hosted business-app database written in Rust. Define fields on an "app", then add, list, update and delete records.

> RKintone is an independent open-source project. It is not affiliated with or endorsed by Cybozu, Inc.; "kintone" is its trademark. It is not compatible with the kintone API or plug-ins.

**Works (v0.1.0)**: create/list/get/delete apps; field types `text`, `number`, `date`, `choice` (optionally required); add/get/list (filter by a field value, paging)/update/delete records; updates check `revision` so others' changes are not overwritten; one JSON file written through a temporary file (a broken file stops startup instead of being overwritten); a small web page.

**Not yet**: users and permissions, process management, views, graphs, attachments, JavaScript customization events, plug-ins, notifications, large data (64 MiB total).

**Run**: `cargo run --release`, then open `http://127.0.0.1:8080/`. Settings: `RKINTONE_DATA`, `RKINTONE_PORT` (binds to 127.0.0.1 only), `RKINTONE_TOKEN`.

**API**: Connect only, no REST. `POST /rkintone.<Service>/<Method>` with `content-type: application/json` and `x-rkintone: 1`; body up to 64 KiB. See the table above for the calls.

**Security**: there are no per-user permissions. To expose it, put a TLS server in front and set `RKINTONE_TOKEN`. Without a token, any `Host` other than 127.0.0.1 or localhost is refused.

**License**: MIT or Apache-2.0.

## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RJSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RJSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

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

## 表(マス目)の画面 / Spreadsheet (`/sheet`)

**日本語 — できること**
- 罫線を引く前から薄いマス目の線が見える表(A〜Z列、200行)。線の表示の切り替え。
- ドラッグ、`Shift`+クリック、`Shift`+矢印、`Ctrl`+矢印、`Ctrl+A` の選択。入力、`F2`、タブ区切りの貼り付けと写し。
- 罫線: 格子・外枠・内側・上下左右・消去、細線・太線・二重線・破線・点線、色。`Ctrl+Shift+&`(外枠)、`Ctrl+Shift+_`(消去)。
- 書式: フォント8種、文字の大きさ、太字・斜体・下線、配置、文字色、塗り、よく使う色。元に戻す・やり直し。
- 部品: チェックボックス、ラジオボタン、スライダー、ボタン(指定のマスに数を足す)、1行目を見出しにしたフォーム入力。
- 計算式: `+ - * / ^ &`、比較(`= <> < <= > >=`)、かっこ、文字列、`$` つきの参照、`SUM AVERAGE MIN MAX COUNT COUNTA INT ABS MOD ROUND ROUNDUP ROUNDDOWN IF IFERROR AND OR NOT COUNTIF SUMIF VLOOKUP LEN LEFT RIGHT MID CONCAT CONCATENATE TRIM UPPER LOWER TODAY`。
- 行と列の挿入・削除(式の参照を直す。表の外へはみ出す場合は行わない)、選んだ行の昇順・降順の並べ替え、下へコピー(`Ctrl+D`)。
- 列幅・行高の指定、選んだマスの上の行(10まで)と左の列(5まで)の固定、表示形式(整数・小数2桁・桁区切り・円・%)。保存する値は変えません。出力した HTML には固定が含まれません。
- フィルター: 見出しのマスを選び、列の値で行を絞り込み(含む・比較、複数列)。保存はしません。
- 写真と動画: マスにアップロードして置き、写真を押して表示・再生。YouTube・Vimeo・ニコニコの URL も置けます(詳しくは下の節)。
- 下の見出し: 追加、切り替え、名前変更、複製、削除、色、並べ替え。
- 印刷設定: 範囲、用紙、向き、余白、拡大縮小、幅合わせ、線・行列番号、白黒、左右中央、繰り返し見出し行、改ページ、ヘッダー・フッター、画面で確認。

**まだ無いもの**: 結合、列幅のドラッグ変更、条件付き書式、日付などの表示形式、上記以外の関数、別の表の参照、グラフ、ピボット、図形、コメント、入力規則、保護、マクロ、同時編集の反映、`Z` より右の列。Excel と同じではありません。

**English — what works**: a grid with visible gridlines (columns A-Z, 200 rows); mouse and keyboard selection; borders (all, outer, inner, each side, clear; five line styles; color); fonts, sizes, bold/italic/underline, alignment, text and fill colors; undo/redo; checkbox, radio, slider, add-a-number button and a data entry form; formulas with `+ - * / ^ &`, comparisons, strings, `$` references and `SUM AVERAGE MIN MAX COUNT COUNTA INT ABS MOD ROUND ROUNDUP ROUNDDOWN IF IFERROR AND OR NOT COUNTIF SUMIF VLOOKUP LEN LEFT RIGHT MID CONCAT CONCATENATE TRIM UPPER LOWER TODAY`; insert and delete rows and columns (references are adjusted), sort the selected rows, fill down (`Ctrl+D`); column width and row height, freezing top rows (up to 10) and left columns (up to 5), number formats (integer, 2 decimals, thousands, yen, percent; stored values are unchanged; HTML export omits freezing); row filtering by column (contains or comparison, several columns; not saved); uploaded photos and videos in cells and YouTube/Vimeo/Niconico links, played on click; bottom sheet tabs (add, switch, rename, duplicate, delete, color, reorder); print settings (range, paper, orientation, margins, scale, fit width, gridlines, headings, black and white, centering, repeated rows, page breaks, header/footer, preview).

**Not yet**: merged cells, drag-to-resize, conditional formatting, date and other number formats, other functions, cross-sheet references, charts, pivot tables, shapes, comments, validation, protection, macros, live collaboration, columns beyond Z. This is not equivalent to Excel.

## テンプレート・読み込み・書き出し / Templates, import and export

**日本語**
- 業務テンプレート24種(日報、営業日報、週報、見積書、発注書、納品書、請求書、領収書、売掛金、買掛金、経費、現金出納、売上、予算実績、在庫、顧客、案件、タスク、勤怠、休暇申請、シフト、議事録、問い合わせ、自動見積もり)。表をテンプレートとして登録・利用・削除できる。
- 初回起動時に「自動見積もり(サンプル)」を登録する(消すと戻らない)。
- 読み込み: `.xlsx` `.xlsm` `.xltx` `.xltm`(値・式・基本の書式と罫線・列幅・行高・固定・数の表示形式)、`.csv` `.tsv` `.txt`(UTF-8 と Shift_JIS)、RKintone の `.json`。A〜Z列・200行まで。マクロは読み込まない。古い `.xls` は非対応。テーマ色、日付の表示形式(数のまま表示)、結合、画像、グラフは読み込まない。
- 書き出し: Excel(値・式・書式・罫線・列幅・行高・固定・表示形式。フォーム部品は値だけ)、CSV、この表(書式つき JSON)、全部(アプリ・レコード・表・テンプレート)。アプリ画面からもアプリ単位で書き出せる。読み込みは追加のみで、1つでも誤りがあれば何も変えない(約4MBまで)。
- 確認: この書き出し処理で作った試験ファイルを、手元の本物の Excel で開き、値・式・書式・罫線・列幅・行高・固定を確認。Excel で作ったファイルは、列幅・行高・固定・表示形式の読み取り処理をその XML で確認(ファイル全体の取り込み操作は未確認)。

**English**
- 24 built-in business templates; any sheet can be saved, reused and deleted as a template. A sample auto-quotation sheet is registered on first start.
- Import: `.xlsx` `.xlsm` `.xltx` `.xltm` (values, formulas, basic styles and borders, column widths, row heights, frozen panes, number formats), `.csv` `.tsv` `.txt` (UTF-8 and Shift_JIS) and RKintone `.json`; columns A-Z, 200 rows. No macros, no old `.xls`; theme colors, date formats (shown as numbers), merges, images and charts are not read.
- Export: Excel (values, formulas, styles, borders, widths, heights, freezing, number formats; form controls become values), CSV, one sheet with styles (JSON), or everything. Imports only add, and are all-or-nothing (about 4 MB).
- Verified: a test file produced by this writer opens in real Excel with the expected values, formulas, styles, borders, sizes and freezing. For an Excel-made file, the size, freeze and number-format readers were checked on its XML (a full import of that file was not run).

## コード出力 / Code output

**日本語**: アプリから、HTML5・CSS3・Bootstrap の画面、TypeScript の元(`app.ts`)、Python(FastAPI、Connect 形式で REST なし)と aruaru-db の表定義を ZIP で出力します。画面は分割ファイルか `index.html` 1つを選べます。画面の表示言語は日本語・英語・中国語・韓国語から複数選べます(項目名は翻訳しません)。表は HTML だけ出力できます(再計算と部品が動き、値は保存しません)。レコードは含みません。利用者の認証が無いので、手元(127.0.0.1)だけで使ってください。確認: 出力したアプリを手元の aruaru-db につないで追加・更新・一覧・削除と拒否を確認し、ブラウザで画面を確認しました。TypeScript の型検査(`tsc`)は未実行です。`app.js` は `scripts/build-export.mjs` が `app.ts` から型を除いて作ります。

**English**: From an app, download a ZIP with an HTML5/CSS3/Bootstrap screen, TypeScript source (`app.ts`), a Python backend (FastAPI, Connect style, no REST) and the aruaru-db table definition. Choose split files or a single `index.html`, and several UI languages (ja, en, zh, ko; field labels are not translated). Sheets can be exported as HTML only (recalculation and controls work, nothing is saved). Records are not included and there is no authentication, so keep it on 127.0.0.1. Verified: the generated app against a local aruaru-db (add, update, list, delete, rejections) and its screen in a browser. `tsc` type checking has not been run.

## 2026-12-06 RKintone の表: フィルター / RKintone sheets: filter

**日本語**
- 見出しのマスを選んで「フィルター」を押すと、列の値で行を絞り込めます。文字は「含む」、`>=100` `<>済` のような比較も使え、複数の列を重ねられます。対象は見出しの下の、空の行まで(合計行が続いていれば対象に入ります)。
- 絞り込み中は、隠れた行を選択・書式・消去・写し・印刷の対象にしません。行列の挿入と削除、並べ替え、下へコピー、貼り付けは先に解除が必要です。罫線は隠れた行にもかかります。
- フィルターは保存せず、表を開き直すと解除されます。出力した HTML や Excel には含まれません。
- 実測: 計算式の試験(フィルターを含む)と `cargo test` 9件が成功。ブラウザで絞り込み、2列の重ねがけ、矢印移動の飛び越し、並べ替えの拒否、解除、CSP 違反なしを確認。印刷物の見た目は未確認。
- 本番の aruaru-db の入れ替えと DB パスワードの交換は、利用者の確認待ちです。

**English**
- Select a heading cell and press Filter to show only matching rows: plain text means "contains", comparisons such as `>=100` or `<>done` work, and several columns combine. The range runs from below the heading to the first empty row (adjacent total rows are included).
- While filtered, hidden rows are excluded from selection, formatting, clearing, copying and printing. Insert/delete, sort, fill down and paste require clearing the filter first. Borders still apply to hidden rows.
- Filters are not saved and clear when the sheet is reopened; they are not part of HTML or Excel export.
- Verified: formula tests (including filtering) and `cargo test` (9) pass; in a browser: filtering, two columns combined, arrow keys skipping hidden rows, sort refusal, clearing, no CSP violations. Printed appearance not checked.
- The production aruaru-db swap and the database password rotation await the user's confirmation.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の結合・条件付き書式・日付の表示形式・グラフ・利用者の権限、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: merged cells, conditional formatting, date formats, charts and per-user permissions in RKintone; masking the gateway log; aruaru.pro reconnection; VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Verify before claiming done, no secrets, no new REST. Every time, update README, CLAUDE, PORTING and POLICY in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.

## 2026-12-06 RKintone の表: 写真・動画のアップロードと動画 URL の再生 / RKintone sheets: photos, videos and video links

**日本語**
- 表のマスに、写真(PNG・JPEG・GIF・WebP、10MB まで)と動画(MP4・WebM、100MB まで)をアップロードして置けます。写真(表紙)を押すと開いて再生します。動画には表紙の写真を後から付けられます。
- YouTube・Vimeo・ニコニコ動画の URL を置くと、押したときに再生します。URL はそのまま保存せず、サイトと動画の番号だけを保存します。
- 中身は `<データのファイル>.media` フォルダーに保存し、Connect(`rkintone.Media/Create・Append・Read・List・Delete・Prune`)で分けて送受信します。全体で 1GB・1000 件まで。種類は先頭のバイトでも確かめます。SVG は受け付けません。
- 注意: YouTube の表紙は表を開くと Google の画像サーバーから読み込みます。再生すると各動画サイトに接続します。
- 注意: JSON の書き出しに写真・動画の中身は含まれません(別の環境では「見つかりません」になります)。バックアップはデータのファイルと `.media` フォルダーを一緒に取ってください。Excel・印刷・出力した HTML では、写真と動画は文字(動画 URL はリンク)になります。
- 実測: `cargo test` 10件と node の試験が成功。ブラウザで写真と約5MBの WebM のアップロード、表紙、写真の表示、動画の再生、YouTube の埋め込み表示(音を出さないため自動再生を切って確認)、開き直し後の保持、CSP 違反なし。
- 未確認: MP4 の再生、Vimeo とニコニコの実際の再生、100MB 近いファイル。アプリのレコードの添付欄は次の作業です。

**English**
- Sheet cells can hold uploaded photos (PNG, JPEG, GIF, WebP up to 10 MB) and videos (MP4, WebM up to 100 MB); clicking the picture opens or plays it, and a poster photo can be added to a video.
- YouTube, Vimeo and Niconico URLs can be placed and played on click; only the site and video id are stored.
- Files live in the `<data file>.media` folder and travel in chunks over Connect (`rkintone.Media/Create, Append, Read, List, Delete, Prune`), limited to 1 GB and 1000 files; the content is checked against its type and SVG is refused.
- Note: YouTube thumbnails load from Google's image server when a sheet is open, and playing contacts the video site.
- Note: JSON export does not include media bytes; back up the data file together with the `.media` folder. Excel, print and exported HTML show media as text (video links as links).
- Verified: `cargo test` (10) and node tests pass; in a browser: uploading a photo and a ~5 MB WebM, posters, showing the photo, playing the video, the YouTube embed (autoplay disabled for the test to avoid sound), persistence after reload, no CSP violations.
- Unverified: MP4 playback, real Vimeo and Niconico playback, files near 100 MB. An attachment field for app records is next.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone のアプリのレコードの写真・動画欄、結合・条件付き書式・日付の表示形式・グラフ・利用者の権限、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: photo/video fields in RKintone app records, merged cells, conditional formatting, date formats, charts, per-user permissions; masking the gateway log; aruaru.pro reconnection; VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.

## 2026-12-06 RKintone のアプリ: 写真・動画の項目 / RKintone apps: photo and video fields

**日本語**
- アプリの項目の型に `photo`(写真)と `video`(動画)を追加しました。レコード追加でファイルを選んで送れます。動画はファイルの代わりに YouTube・Vimeo・ニコニコの URL も入れられます。一覧の表紙を押すと表示・再生します。
- 「未使用の写真・動画を削除」は、レコード・表・テンプレートのどこからも使われていないものだけを消します。
- 不具合の修正: 別の環境へ JSON を読み込むと、同じ番号の別の写真を指すことがありました。同じ写真(番号・名前・種類・大きさが一致)がある場合だけ参照を残し、それ以外は「見つかりません」にします。
- 実測: `cargo test` 10件と node の試験が成功。ブラウザで、項目の作成、写真の送信と表示、YouTube の URL の表紙、知らない URL の拒否、CSP 違反なし、表の画面が引き続き動くことを確認。
- 未対応・未確認: レコードの編集画面、出力した Python・TypeScript アプリでの写真と動画(番号の文字として扱います)。アプリ画面の動画ファイル送信は表と同じ処理で、アプリ画面では未実行です。

**English**
- App fields gain the types `photo` and `video`. Adding a record uploads the chosen file; a video may instead be a YouTube, Vimeo or Niconico URL. Clicking the picture in the list shows or plays it.
- "Remove unused media" deletes only files not referenced by any record, sheet or template.
- Fixed: importing JSON into another instance could point at a different photo with the same number. References are now kept only when the same file (number, name, type, size) exists; otherwise they show as not found.
- Verified: `cargo test` (10) and node tests pass; in a browser: creating the fields, uploading and showing a photo, the YouTube thumbnail, rejecting an unknown URL, no CSP violations, and the sheet page still working.
- Not supported / unverified: a record edit screen, and media in generated Python/TypeScript apps (treated as id text). Video file upload from the app page uses the same code as sheets but was not run there.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone のレコードの編集画面、結合・条件付き書式・日付の表示形式・グラフ・利用者の権限、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: a record edit screen in RKintone, merged cells, conditional formatting, date formats, charts, per-user permissions; masking the gateway log; aruaru.pro reconnection; VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.

## 2026-12-06 RKintone: 実用の自動見積もりと業務アプリ24種 / A usable quotation sheet and 24 business apps

**日本語**
- 自動見積もりを実務向けの「御見積書」に作り直しました。品目と数量を入れると、単価表から単価と単位が入り、金額・値引き・消費税・合計が出ます。単価表は右側にあり、印刷範囲(A1:E26)の外です。値引き率と税率は変えられます。単価表に無い品目は単価を直接入力します。
- 業務アプリのひな形を24種類追加しました。事務所: 顧客、案件、タスク、経費精算、備品、来客、稟議、問い合わせ。店舗: 商品台帳、在庫、日次売上、予約、発注、衛生点検。製造・品質: 受入検査、工程内検査、出荷検査、不具合報告、是正処置、設備点検、測定器の校正、生産日報、ヒヤリハット、変化点管理。
- 計算項目(`calc:式`、`+ - * /`、`round` `floor` `ceil`)を追加し、不良率や在庫などをサーバーで自動計算します。
- レコードの編集と検索を追加しました。画面は先頭500件を表示・検索します。
- 実測: `cargo test`(単体2件・API 11件)と node の試験が成功。ブラウザで見積書の自動計算(合計 290,765 円まで手計算と一致)、生産日報の作成・追加・編集・検索、CSP 違反なし。印刷範囲の行数と列数を確認(紙への印刷は未確認)。
- 注意: 既に使っているデータでは、最初に登録された古いサンプルは変わりません。テンプレートの「自動見積もり・見積書」から新しい表を作ってください。税の端数処理などは自社の規定と、各業務の項目は現場と合わせて確認してください。法令や規格(インボイス、ISO など)への適合は確認していません。
- 未対応: 出力した Python・TypeScript アプリは計算項目を自動計算しません。承認の流れや利用者ごとの権限はありません。

**English**
- Rebuilt the quotation sheet for real use: enter item and quantity and the unit price and unit come from a price list, with amounts, discount, consumption tax and total. The price list sits outside the print range (A1:E26); rates are editable; items not in the list take a typed price.
- Added 24 app templates for offices (customers, deals, tasks, expenses, assets, visitors, approvals, inquiries), shops (products, stock, daily sales, reservations, orders, hygiene) and manufacturing and quality (incoming, in-process and shipping inspection, defects, corrective actions, equipment checks, gauge calibration, production reports, near misses, change control).
- Added calculated fields (`calc:expression` with `+ - * /`, `round`, `floor`, `ceil`) computed on the server, plus record editing and search (the first 500 records).
- Verified: `cargo test` (2 unit, 11 API) and node tests pass; in a browser: quotation totals matching a hand calculation, creating the production report app, adding, editing and searching, no CSP violations. Print range dimensions checked; printing on paper not checked.
- Note: existing data keeps the old sample; create a new sheet from the quotation template. Check rounding rules and fields against your own practice; compliance with laws or standards (invoice system, ISO) was not verified.
- Not supported: generated Python/TypeScript apps do not compute calculated fields; no approval workflow or per-user permissions.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の出力アプリの計算項目対応、利用者の権限と承認、一覧の集計とグラフ、結合・条件付き書式・日付の表示形式、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: calculated fields in generated apps, per-user permissions and approvals, totals and charts, merged cells, conditional formatting, date formats, masking the gateway log, aruaru.pro reconnection, VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.

## 2026-12-06 RKintone の出力アプリ: 計算項目と写真・動画の項目 / Generated apps: calculated and media fields

**日本語**
- 出力する Python(FastAPI)アプリが、計算項目をサーバーで計算するようになりました(`eval` は使わない)。画面の入力欄には計算項目を出しません。
- 写真と動画の項目は、出力アプリでは URL を入れる文字の欄です(アップロードはありません)。`https://` の値だけリンクにします。
- 実測: `cargo test`(単体2件・API 11件)成功。「生産日報」のひな形から出力したアプリを手元の aruaru-db につなぎ、追加・更新・一覧で良品数 494、達成率 100、不良率 1.2、0 で割る場合は空欄になることを確認。式の計算は RKintone と同じ試験値で一致。ブラウザで入力欄に計算項目が無いことと、値がそのまま文字で出ることを確認(静的サーバーでの表示確認で、画面からの保存は未実行)。
- 未確認: TypeScript の型検査(`tsc`)。

**English**
- The generated Python (FastAPI) app now computes calculated fields on the server (no `eval`), and its form omits them.
- Photo and video fields become URL text fields in generated apps (no uploads); only `https://` values are linked.
- Verified: `cargo test` (2 unit, 11 API) passes. An app generated from the production-report template, connected to a local aruaru-db, gave 494 good units, 100 achievement and 1.2 defect rate on add, update and list, and blank on division by zero. The expression results match RKintone's test values. In a browser the form has no calculated inputs and values render as plain text (checked with a static server; saving from the screen was not run).
- Unverified: TypeScript type checking (`tsc`).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の一覧の集計とグラフ、利用者の権限と承認、結合・条件付き書式・日付の表示形式、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: totals and charts for RKintone lists, per-user permissions and approvals, merged cells, conditional formatting, date formats, masking the gateway log, aruaru.pro reconnection, VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.

## 2026-12-06 kintone との相互変換 / Conversion from and to kintone

**日本語**
- 画面の「kintone との相互変換」と `rkintone.Kintone/Import|Export|Pull|Push` を追加しました。
- ファイル: kintone のフィールド定義 JSON と、レコード(JSON か UTF-8 の CSV)を取り込めます。書き出しは ZIP(`kintone-fields.json`・`records.json`・`records.csv`)です。
- URL: `https://〜.cybozu.com/k/番号/` と API トークンで取り込み・追加します。他のホストや http は拒否します。トークンは保存もログ出力もしません。送信は追加だけなので、何度も送ると重複します。
- 対応しない型(テーブル、関連レコードなど)は飛ばして注意に出します。計算式は丸めの形だけ引き継ぎ、ほかは数値になります。写真・動画の中身は送りません。
- `pl2pl kintone` は、フィールド定義 JSON(とレコード JSON)があれば `rkintone-import.json` を出します。そのまま `rkintone.Kintone/Import` に渡せます。
- 確認済み: 単体 5 件と API 11 件の試験、ブラウザでのファイル取り込み・ZIP 書き出し・不正な URL の拒否、pl2pl の出力の取り込み。
- **未確認**: 本物の kintone アカウントに対する URL の取り込み・追加(偽の通信での試験だけです)。

**English**
- Added a "Convert from and to kintone" panel and `rkintone.Kintone/Import|Export|Pull|Push`.
- Files: import a kintone field definition JSON plus records (JSON or UTF-8 CSV). Export gives a ZIP (`kintone-fields.json`, `records.json`, `records.csv`).
- URL: pull from or add to `https://*.cybozu.com/k/<app>/` with an API token. Other hosts and plain http are rejected. The token is never stored or logged. Push only adds records, so sending twice duplicates them.
- Unsupported types (tables, related records and so on) are skipped with a warning. Only rounding-style formulas carry over as calculations; others become numbers. Photo and video contents are not sent.
- `pl2pl kintone` writes `rkintone-import.json` when it finds a field definition JSON (and records JSON); post it to `rkintone.Kintone/Import` as is.
- Verified: 5 unit and 11 API tests, browser file import, ZIP export and bad-URL rejection, and importing pl2pl's output.
- **Not verified**: URL pull and push against a real kintone account (tested with a fake transport only).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・一覧の集計・セル結合です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions, list totals and merged cells in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Each iteration update README, CLAUDE, PORTING and POLICY in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 一覧の集計 / Record totals

**日本語**
- アプリの画面に「集計」を追加しました。数と計算の項目の件数・合計・平均・最小・最大を、全体と、文字・選択・日付(月ごと)の項目別に表示します(`rkintone.Records/Summary`、読み取りトークンでも可、まとまりは500まで)。
- 保存されている全レコードが対象で、画面の検索の絞り込みは反映しません。
- 確認: 単体5件・API12件の試験と、ブラウザで経費精算アプリの月別集計。

**English**
- Added a "Totals" panel to apps: count, sum, average, min and max of number and calculated fields, overall and grouped by a text, choice or date (per month) field (`rkintone.Records/Summary`, allowed with the read token, up to 500 groups).
- It covers all stored records and ignores the on-screen search filter.
- Verified: 5 unit and 12 API tests, and monthly totals of the expenses app in a browser.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・セル結合・グラフです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions, merged cells and charts in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 集計の棒グラフ / Bar chart of totals

**日本語**
- 「集計」でまとめる項目を選ぶと、まとまりごとの横棒グラフを表示します。項目と値(合計・平均・最小・最大)を選べます。負の値は左へ伸びます。狭い画面では縮めて表示します。
- 確認: ブラウザで棒の位置と幅(正負の値)、狭い画面での表示、CSP 違反なし。単体5件・API12件の試験も成功。折れ線・円グラフはありません。

**English**
- Choosing a group field in "Totals" now draws a horizontal bar chart per group, with a selectable field and value (sum, average, min, max). Negative values extend left; it shrinks on narrow screens.
- Verified in a browser: bar positions and widths (positive and negative), narrow-screen layout, no CSP violations; 5 unit and 12 API tests pass. No line or pie charts.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・表のセル結合です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and merged cells in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 表のセル結合 / Merged cells in sheets

**日本語**
- 表に「セル結合」「結合解除」を追加しました。左上以外の中身は確認してから消します。元に戻せます。
- 行や列の挿入・削除で結合範囲も移動します。矢印キーは結合の外へ出ます。印刷と Excel(.xlsx)の読み書きにも反映します。
- 結合を含む範囲の並べ替えと下へコピーはできません。絞り込み中は結合せずに表示します。**コード出力(HTML など)には結合は反映されません**。
- 確認: API13件・単体5件・数式の試験と、ブラウザでの結合・移動・挿入・元に戻す・再読み込み・印刷用の表・xlsx の書き出しと読み戻し。本物の Excel では未確認です。

**English**
- Added Merge and Unmerge to sheets. Content outside the top-left cell is cleared after confirmation; undo works.
- Inserting or deleting rows and columns moves merges; arrow keys leave a merged cell; printing and .xlsx import/export include merges.
- Sorting and fill-down are refused on ranges with merges; merges are not drawn while filtering. **Generated code (HTML and so on) does not include merges.**
- Verified: 13 API tests, 5 unit tests, formula tests, and in a browser merge, navigation, insert, undo, reload, the print table and an xlsx round trip. Not checked in real Excel.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・条件付き書式です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and conditional formatting in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 ホームページビルダー / Website builder

**日本語**
- `/site` にホームページビルダーを追加しました。部品はクリックかドラッグで追加し、「移動」のつまみや ↑↓ で並べ替えます。文字はページ上で直接直せます。変更は自動保存し、元に戻せます。
- 部品: 大見出し帯・見出し・文章・写真・ボタン・箇条書き・表・横並びカード・動画(URL かファイル)・お問い合わせ(メールへのリンク)・アプリのレコード一覧・区切り線・余白。
- 応用: 複数ページとメニュー、色・文字の形・本文の幅、ひな形5種(白紙・会社・お店・工場・作品集)、PC/タブレット/スマホ幅の確認。
- 「公開用に書き出す」は HTML・style.css・写真の ZIP です。中身をそのまま Web サーバーに置きます。**自動で公開する機能はありません**。アプリの一覧を置くと、その内容が公開されます(書き出し前に確認します)。
- API: `rkintone.Sites/List|Get|Create|Save|Delete`。リンクは https・http・mailto・tel・ページ内のみ。全体の書き出し・読み込みと、未使用写真の削除にもサイトを含めます。
- 確認: 単体5件・API14件の試験。ブラウザで、ひな形作成、全部品の追加、ページ上の文字の入力、写真アップロード、元に戻す、自動保存、書き出した ZIP の中身(文字はエスケープ)と表示、CSP 違反なし。ドラッグはブラウザのドラッグイベントを発生させて確認し、**実際のマウスでのドラッグとスマホのタッチ操作は未確認**です。入力フォームの送信受付、独自ドメインへの公開はありません。

**English**
- Added a website builder at `/site`. Add blocks by click or drag, reorder with the grip or arrows, edit text on the page. Changes autosave and can be undone.
- Blocks: hero, heading, text, image, button, list, table, cards, video (URL or file), contact (mail link), app record list, divider, spacer.
- Advanced: multiple pages with a menu, colours, font and width, five templates (blank, company, shop, factory, portfolio), PC/tablet/phone preview.
- Export produces a ZIP of HTML, style.css and media to place on any web server. **There is no automatic publishing.** App record lists make those records public (confirmed before export).
- API: `rkintone.Sites/List|Get|Create|Save|Delete`. Links are limited to https, http, mailto, tel and pages. Full export/import and media pruning include sites.
- Verified: 5 unit and 14 API tests; in a browser template creation, every block, typing on the page, image upload, undo, autosave, the exported ZIP content (text escaped) and its rendering, no CSP violations. Drag and drop was checked with dispatched drag events; **a real mouse drag and touch were not verified**. No form submission handling or domain publishing.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。RKintone のホームページビルダー(/site)を続けて強化してください(部品の追加、スマホ用メニュー、フォーム、公開手順など)。あとは利用者ごとの権限と条件付き書式です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Keep improving the RKintone website builder at /site (more blocks, mobile menu, forms, publishing steps), then per-user permissions and conditional formatting. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 ホームページビルダー: 写真のドロップ・配色・よくある質問 / Builder: photo drop, colour sets, FAQ

**日本語**
- パソコンの写真(png・jpeg・gif・webp、一度に20枚まで)をページへドラッグすると、写真の部品になります。写真が未設定の枠は、押すとファイルを選べます。
- 配色6種をワンクリックで切り替えられます。
- 「よくある質問」の部品を追加しました(公開ページでは押すと答えが開きます)。
- 確認: 単体5件・API14件の試験と、ブラウザで写真のドロップ(ドラッグの信号をプログラムから送出)、写真以外の拒否、配色の切り替え、質問の書き出し、CSP 違反なし。実際のマウスでのドロップと、空の枠を押すファイル選択は未確認です。

**English**
- Dragging photos from the computer (png, jpeg, gif, webp, up to 20) onto the page creates image blocks. An empty photo frame opens the file chooser.
- Six one-click colour sets.
- New FAQ block (answers open on click on the published page).
- Verified: 5 unit and 14 API tests, and in a browser a photo drop (dispatched drag events), rejection of non-images, colour switching, FAQ export, no CSP violations. A real mouse drop and the click-to-choose frame were not verified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。RKintone のホームページビルダー(/site)の強化(スマホ用メニュー、2列の写真と文章、公開手順)と、利用者ごとの権限・条件付き書式を進めてください。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Keep improving the RKintone website builder (mobile menu, two-column image and text, publishing steps), then per-user permissions and conditional formatting. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 ホームページビルダー: スマホ用メニュー・写真と文章・公開手順 / Builder: mobile menu, image and text, publishing steps

**日本語**
- 幅600px以下では「☰ メニュー」を押すとメニューが開きます(スクリプトなし)。
- 「写真と文章」の2列の部品を追加しました。そろえを「右」にすると写真が右になり、狭い画面では縦に並びます。
- 書き出す ZIP に公開の手順 `PUBLISH.txt` を入れました。
- 確認: 単体5件・API14件の試験と、ブラウザで広い幅と375px幅のメニュー・2列の並び、右寄せ、書き出しの内容、CSP 違反なし。実機のスマホでは未確認です。

**English**
- At 600px or narrower, the menu opens from a "☰" button (no scripts).
- New two-column "image and text" block; align right puts the image on the right; stacks on narrow screens.
- The export ZIP now includes publishing steps in `PUBLISH.txt`.
- Verified: 5 unit and 14 API tests, and in a browser the menu and columns at wide and 375px widths, right alignment, export contents, no CSP violations. Not checked on a real phone.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限と条件付き書式、ホームページビルダーのさらなる強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and conditional formatting in RKintone, plus further website builder work. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 表の条件付き書式 / Conditional formatting in sheets

**日本語**
- 範囲を選んで「条件付き書式」を押し、条件(`>100`・`<=0`・`=済`・`<>0`・含む文字)を入れると、合うマスに上の「塗り」と「文字色」を当てます。空のマスには当てません。「条件を消す」で外せます。
- 値の変更にその場で追従し、行や列の挿入・削除で範囲も移動します。印刷にも反映します。**Excel の読み書きとコード出力には反映されません**。
- 確認: 数式の試験、単体5件・API14件の試験と、ブラウザで適用・値の変更・印刷用の表・行の挿入・解除・元に戻す、CSP 違反なし。

**English**
- Select cells, press "Highlight if" and enter a condition (`>100`, `<=0`, `=done`, `<>0`, or contained text); matching cells take the current fill and text colours. Empty cells are skipped. "Clear rules" removes them.
- Updates as values change, moves with inserted or deleted rows and columns, and applies to printing. **Not carried into .xlsx import/export or generated code.**
- Verified: formula tests, 5 unit and 14 API tests, and in a browser apply, value change, print table, row insert, clear, undo, no CSP violations.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限、表のグラフ、ホームページビルダーのさらなる強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and sheet charts in RKintone, plus further website builder work. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 表のグラフ / Charts in sheets

**日本語**
- 左の列が項目名、右が数の範囲を選んで「グラフ」を押すと、棒・折れ線・円グラフを表示し、SVG 画像で保存できます。1行目が文字なら系列名になります(系列は8つまで)。円は最初の系列の正の値だけです。
- グラフは表に保存されず、印刷や Excel にも含まれません。
- 確認: 試験(単体5件・API14件・数式とグラフのデータ)と、ブラウザで3種類の描画、円の割合の合計100%、SVG 保存、CSP 違反なし。

**English**
- Select a range with labels on the left and numbers to the right and press "Chart" for bar, line or pie, saveable as SVG. A text first row names the series (up to 8). Pie uses the positive values of the first series.
- Charts are not stored in the sheet and are not part of printing or Excel files.
- Verified: tests (5 unit, 14 API, formula and chart data) and in a browser all three types, pie percentages summing to 100%, SVG save, no CSP violations.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限、ホームページビルダーのさらなる強化、pl2pl と RKintone の連携です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions in RKintone, further website builder work, and pl2pl-RKintone integration. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 利用者ごとの権限 / Per-user permissions

**日本語**
- 環境変数 `RKINTONE_USERS` に JSON ファイルを指定すると、利用者ごとのトークンを使えます。例: `[{"name":"clerk","token_sha256":"<64桁>","write":true,"apps":[1]}]`。`apps` は `"all"` かアプリ番号の一覧で、省略はできません。
- トークンのハッシュは `rkintone hash-token`(標準入力、16文字以上)で作ります。ファイルにトークンそのものは書きません。
- アプリを限った利用者は、そのアプリのレコードの閲覧(`write:true` なら追加・更新・削除・CSV 読み込み)だけができます。表・サイト・写真と動画・全体の書き出しは使えません。`apps:"all"` で `write:false` は読み取り専用です。
- 画面は利用者向けに隠していないので、許可されない操作はエラー表示になります。写真・動画の項目は表示できません。承認の流れと、利用者ごとの操作記録はありません。設定の変更は再起動で反映します。
- 確認: 単体5件・API15件の試験と、起動した実サーバーに curl で許可・拒否(403・401)。**画面からの利用者ログインは未確認**です。

**English**
- Point `RKINTONE_USERS` at a JSON file to use per-user tokens, e.g. `[{"name":"clerk","token_sha256":"<64 hex>","write":true,"apps":[1]}]`. `apps` is `"all"` or a list of app numbers and cannot be omitted.
- Create hashes with `rkintone hash-token` (stdin, 16+ characters). The file never holds the token itself.
- App-limited users can only read records of their apps (add, update, delete and CSV import with `write:true`). Sheets, sites, media and full export are denied. `apps:"all"` with `write:false` is read-only.
- The UI is not tailored per user, so disallowed actions show errors; photo and video fields cannot be displayed. No approval flow or per-user audit log. Changes need a restart.
- Verified: 5 unit and 15 API tests, and allow/deny (403, 401) with curl against a running server. **Using a user token through the UI was not verified.**

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーのさらなる強化、利用者の画面対応、pl2pl と RKintone の連携です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: further website builder work, per-user UI, and pl2pl-RKintone integration. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 画面を利用者の権限に合わせる / UI follows user permissions

**日本語**
- トップ画面が `rkintone.Session/Me` で権限を聞き、アプリを限った利用者には作成・ひな形・kintone・全体の入出力・コード出力・他の画面へのリンクを、読み取り専用には追加・編集・削除・取り込みを隠します。利用者名も表示します。トークンを替えると前の利用者の表示を消します。
- 許可の判定はサーバーが行います(隠すのは見た目だけです)。表とホームページの画面は合わせていません。
- 確認: 単体5件・API15件の試験と、ブラウザで管理者と「読み取り専用・アプリ限定」の利用者を切り替えて表示を確認。直前の記録の「画面からの利用は未確認」はこの範囲で解消です。

**English**
- The top page asks `rkintone.Session/Me` and hides creation, templates, kintone, full import/export, code output and other pages from app-limited users, and add/edit/delete/import from read-only users. It shows the user name and clears the previous user's view when the token changes.
- Permission checks happen on the server; hiding is cosmetic. The sheet and website pages are not tailored.
- Verified: 5 unit and 15 API tests, and in a browser switching between the admin and a read-only app-limited user. This resolves the earlier "UI use not verified" for the top page.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーのさらなる強化と、pl2pl と RKintone の連携です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: further website builder work and pl2pl-RKintone integration. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 SQL の表定義から RKintone のアプリへ / SQL table definitions to RKintone apps

**日本語**
- `pl2pl sql2rkintone <dir|file> --out <dir>` を追加しました。`CREATE TABLE`(`.sql`・`.ddl`)から `rkintone-package.json` と説明 `RKINTONE.md` を出します。そのまま RKintone の `rkintone.Data/Import` に渡せます。
- 数の型は数値、`date` は日付、`enum` は選択、ほかは文字にします。`NOT NULL` で既定値や自動採番がない列は必須にします。**データ、主キー、外部キー、索引、ビューは移しません**。方言のすべてには対応していません(読めない列は説明に出します)。
- 確認: pl2pl の試験と、MySQL と PostgreSQL 風の見本を変換して、起動した RKintone に取り込み、アプリ2つと項目の型を確認。

**English**
- Added `pl2pl sql2rkintone <dir|file> --out <dir>`: from `CREATE TABLE` in `.sql`/`.ddl` it writes `rkintone-package.json` plus `RKINTONE.md`; post the JSON to RKintone's `rkintone.Data/Import`.
- Numeric types become numbers, `date` dates, `enum` choices, everything else text. `NOT NULL` columns without a default or auto number are required. **Data, primary and foreign keys, indexes and views are not moved.** Not every dialect is covered; unread columns are listed.
- Verified: pl2pl tests, and converting MySQL- and PostgreSQL-style samples, importing into a running RKintone and checking the two apps and field types.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は sql2rkintone のデータ(INSERT)対応、ホームページビルダーの強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: INSERT data support in sql2rkintone and further website builder work. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 sql2rkintone が INSERT のデータも取り込む / sql2rkintone now moves INSERT data

**日本語**
- `pl2pl sql2rkintone`(c98a544)は、CREATE TABLE に加えて INSERT 文の行を RKintone のレコードとして `rkintone-package.json` に入れます。
- 列の指定がない INSERT は表の列順で対応させます。型に合わない任意の値(例: `0000-00-00`)は空にし、必須の値が無い行や列数が合わない行は飛ばして件数を報告します。
- 実測: cargo test 全件成功(単体145件ほか)。見本の SQL(日本語の表名、引用符のエスケープ、NULL)を一時 RKintone に取り込み、Records/List で 2 件を確認しました。
- 未確認・非対応: INSERT 以外(COPY など)のデータは移しません。すべての SQL 方言と大きなダンプは確認していません。取り込みは 4MiB までです。

**English**
- `pl2pl sql2rkintone` (c98a544) now puts rows from INSERT statements into `rkintone-package.json` as RKintone records, in addition to CREATE TABLE.
- INSERTs without a column list follow the table's column order. Optional values that do not fit the type (e.g. `0000-00-00`) are blanked; rows missing a required value or with a wrong column count are skipped and counted in the report.
- Measured: all cargo tests pass (145 unit tests plus others). A sample dump (Japanese table name, escaped quote, NULL) was imported into a temporary RKintone and Records/List returned the 2 records.
- Unverified / unsupported: data outside INSERT (e.g. COPY) is not moved. Not every SQL dialect or large dumps were tried. Import is limited to 4MiB.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化と、表・サイト画面を利用者の権限に合わせることです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: improve the website builder and make the sheet and site pages follow user permissions. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone ホームページビルダー: 写真ギャラリーと部品の貼り付け / RKintone website builder: photo gallery and block paste

**日本語**
- RKintone(9978355)に「写真ギャラリー」の部品を足しました。写真はまとめて選べます(1部品30枚まで)。公開ページでは写真を押すと大きく表示し、もう一度押すと戻ります。スクリプトは使いません。
- 部品を Ctrl+C / Ctrl+V(またはボタン)でコピー・貼り付けできます。別のページや別のサイトにも貼れます。「ページを複製」も足しました。
- 実測: cargo test 全件、数式・グラフの試験が成功。ブラウザで、2枚の写真の追加、コピーと貼り付け(キー操作はスクリプトから送信)、ページの複製、保存、書き出し内容、拡大表示を確認しました。
- 未確認: 実物のキーボードとマウス、実機のスマホ、書き出した ZIP を別の Web サーバーに置いた表示。

**English**
- RKintone (9978355) gains a photo gallery block. Several photos can be picked at once (up to 30 per block). On the published page, clicking a photo enlarges it and clicking again closes it, without any script.
- Blocks can be copied and pasted with Ctrl+C / Ctrl+V (or buttons), also across pages and sites. A "duplicate page" button was added.
- Measured: all cargo tests and the formula/chart tests pass. In the browser: adding two photos, copy and paste (key events sent by script), page duplication, saving, export contents and the enlarged view were checked.
- Unverified: a physical keyboard and mouse, a real phone, and the exported ZIP served by another web server.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーのさらなる強化と、表・サイト画面を利用者の権限に合わせることです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work, and make the sheet and site pages follow user permissions. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: 表とホームページの画面を利用者の権限に合わせる / RKintone: sheet and site pages follow permissions

**日本語**
- RKintone(6bc45ad)で、閲覧のみの利用者には表とホームページの画面の編集操作を出さないようにしました。表の閲覧・書き出し・グラフ、サイトの閲覧・表示幅の切り替え・書き出しは使えます。
- アプリを限った利用者には、表とホームページの画面を使えないことを表示します。拒否はこれまでどおりサーバーが行います。
- 実測: cargo test 全件成功。テスト用の利用者(閲覧のみ・アプリ限定・管理者)を一時サーバーに作り、実ブラウザで3通りの表示と、閲覧のみで編集が変わらないことを確認しました。確認後、一時の設定は削除しました。
- 未確認: すべての操作を1つずつ閲覧のみで試してはいません(変更はサーバーが拒否します)。

**English**
- In RKintone (6bc45ad), read-only users no longer see editing controls on the sheet and website pages. They can still view and export sheets, draw charts, view sites, switch preview widths and export them.
- Users limited to certain apps are told these two pages are not available to them. The server still enforces the rules.
- Measured: all cargo tests pass. With temporary test users (read only, app limited, admin) on a temporary server, the three views and the fact that a read-only edit changes nothing were checked in a real browser. The temporary settings were removed afterwards.
- Unverified: not every operation was tried one by one as a read-only user (the server rejects changes).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化と、RKintone の申請・承認の流れ(kintone のプロセス管理相当)です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work and an approval workflow in RKintone (like kintone process management). No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: 申請・承認の流れ(kintone のプロセス管理相当) / RKintone: approval workflow

**日本語**
- RKintone(29bcec8)で、アプリごとに状態(例: 下書き→申請中→承認)と操作を設定できるようになりました。一覧に状態と操作ボタンが出て、状態の欄にマウスを置くと履歴(日時・利用者・操作)が見えます。
- 操作ごとに実行できる利用者を限れます。状態の末尾に ! を付けると、その状態のレコードは編集と削除ができません。
- API は Connect の `rkintone.Process/Set` と `rkintone.Records/Act` です。書き出し・読み込みで設定と状態・履歴も移ります。
- 実測: cargo test 全件成功(流れの試験を追加)、数式・グラフの試験も成功。実ブラウザで、例の流れを保存し、申請→承認と進めて固定されることと履歴を確認しました。
- 限界: トークンを利用者ごとに分けていない場合と管理者トークンは、どの操作も実行でき、履歴の利用者は空です。通知、条件分岐、複数人の全員承認はありません。CSV と kintone 用の書き出しには状態を含めません。kintone のプロセス管理設定の取り込みは未対応です。

**English**
- RKintone (29bcec8) now lets each app define statuses (e.g. draft, requested, approved) and actions. The record list shows the status and action buttons; hovering the status shows the history (time, user, action).
- Actions can be limited to named users. A status ending with ! locks its records against editing and deletion.
- The API is Connect: `rkintone.Process/Set` and `rkintone.Records/Act`. Data export and import carry the settings, statuses and history.
- Measured: all cargo tests pass (a workflow test was added), as do the formula and chart tests. In a real browser the sample workflow was saved, a record was requested and approved, and the lock and history were checked.
- Limits: without per-user tokens, and with the admin token, every action is allowed and the history has no user name. No notifications, conditional branches or all-approver steps. CSV and kintone exports omit statuses. Importing kintone process settings is not supported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は kintone のプロセス管理設定の取り込みと、ホームページビルダーの強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: import kintone process management settings and improve the website builder. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: kintone のプロセス管理も相互変換 / RKintone: kintone process management converts both ways

**日本語**
- RKintone(014fa48)の kintone 取り込みで、プロセス管理の設定(`/k/v1/app/status.json` の応答)と、レコードの今の状態を引き継ぐようになりました。ファイル取り込みでは JSON を任意で選びます。URL 取り込みでは自動で読み、読めない場合は注意を出してレコードの取り込みを続けます。
- 書き出しの ZIP には、申請・承認の設定があるとき `process.json` が入ります。
- 実測: cargo test 全件成功(往復の試験を追加)。実ブラウザでファイルから取り込み、状態・操作ボタン・書き出しを確認しました。
- 限界: kintone の担当者と操作の実行条件、編集禁止の指定、実行できる利用者の指定は移りません。レコードの状態と履歴は kintone へは移りません。実際の kintone アカウントでの URL 取り込み、書き出した `process.json` の kintone への登録は未確認です。

**English**
- RKintone's (014fa48) kintone import now carries process management settings (the `/k/v1/app/status.json` response) and each record's current status. For file import the JSON is optional. URL import reads it automatically and, if it cannot, adds a warning and still imports the records.
- The export ZIP contains `process.json` when the app has a workflow.
- Measured: all cargo tests pass (a round-trip test was added). In a real browser a file import was done and the status, action buttons and export were checked.
- Limits: kintone assignees and action conditions, locked statuses and allowed users are not carried over. Record statuses and history do not move to kintone. URL import against a real kintone account and registering the exported `process.json` in kintone are unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化と、pl2pl の kintone 変換にプロセス管理を足すことです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work, and add process management to pl2pl's kintone conversion. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 pl2pl kintone がプロセス管理の設定も取り込み本文に入れる / pl2pl kintone now includes process settings

**日本語**
- `pl2pl kintone`(c7de907)は、フォルダーに kintone のプロセス管理の JSON(`app/status` の応答)があると、`rkintone-import.json` の `status` に入れます。RKintone に取り込むと状態・操作・レコードの状態が引き継がれます。
- 実測: cargo test 全件成功。定義・レコード・プロセス管理の見本を変換し、一時の RKintone に取り込んで、設定とレコードの状態を確認しました。
- 限界: 該当する JSON がフォルダーに2つ以上あるときは選びません。担当者と実行条件は移りません。実際の kintone の応答では確認していません。

**English**
- `pl2pl kintone` (c7de907) now puts a kintone process management JSON (`app/status` response) found in the folder into the `status` field of `rkintone-import.json`. Importing it into RKintone carries statuses, actions and record statuses over.
- Measured: all cargo tests pass. A sample definition, records and process JSON were converted and imported into a temporary RKintone, and the settings and record status were checked.
- Limits: nothing is chosen when the folder holds more than one matching JSON. Assignees and conditions are not carried. Not checked against real kintone responses.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone ホームページビルダー: 地図・ページの説明・アイコン・公開前チェック / RKintone website builder: map, descriptions, icon, pre-publish check

**日本語**
- RKintone(38e679f)に「地図」の部品を足しました。住所と「地図で開く」ボタンを表示します。地図は埋め込まず、押したときだけ地図のサイトを開きます。
- ページごとの説明(検索や共有で出る文)と、タブの小さな絵(PNG)を設定でき、書き出す HTML に入ります。
- 「公開前チェック」で、説明の無いページ、写真や代替文字の無い部品、リンク先の無いボタン、見本のメールアドレスなどを一覧にします。
- 実測: cargo test 全件成功。実ブラウザで追加・保存・チェックの表示と、書き出した HTML の内容を確認しました。
- 未確認: 実際の検索結果や共有での見え方、公開した Web サーバーでの表示。地図のリンクは開いて確かめていません。

**English**
- RKintone (38e679f) gains a map block showing an address and an "open in maps" button. No map is embedded; the map site opens only when clicked.
- Each page can have a description (used by search and sharing) and the site a tab icon (PNG); both go into the exported HTML.
- "Pre-publish check" lists pages without descriptions, blocks missing photos or alt text, buttons without links, sample e-mail addresses and so on.
- Measured: all cargo tests pass. In a real browser adding, saving, the check output and the exported HTML were verified.
- Unverified: how search results and sharing actually look, display on a published web server; the map link was not opened.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の一覧の絞り込みと通知など kintone 相当の残り機能です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: remaining kintone-like features in RKintone such as saved list filters and notifications. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: 保存した一覧(絞り込みと並べ替え) / RKintone: saved list views

**日本語**
- RKintone(5195cc2)で、アプリごとに一覧を保存できるようになりました。条件(同じ・違う・含む・大小)と並べ替えを画面の選択欄で指定し、上の「一覧」で切り替えます。申請・承認の状態も条件にできます。
- API は `rkintone.Views/Set` と、`rkintone.Records/List` の `view` です。データの書き出し・読み込みで一覧も移ります。
- 実測: cargo test 全件成功(試験を追加)。実ブラウザで保存、絞り込みと並び順、追加後も一覧が保たれること、削除を確認しました。
- 限界: 条件はすべて満たす場合だけ(「または」は無し)。画面の欄は3つまでです。列の選択はできません。集計と CSV の書き出しは全レコードが対象です。kintone の一覧設定の取り込みは未対応です。

**English**
- RKintone (5195cc2) can now save list views per app. Conditions (equal, different, contains, greater/less) and sorting are chosen with drop-downs and switched with the "view" selector. Workflow status can be a condition.
- The API is `rkintone.Views/Set` and the `view` field of `rkintone.Records/List`. Data export and import carry views.
- Measured: all cargo tests pass (a test was added). In a real browser saving, filtering and order, keeping the view after adding a record, and deletion were checked.
- Limits: conditions are combined with "and" only. The screen offers three condition rows. Columns cannot be chosen. Totals and CSV export still cover all records. kintone view settings are not imported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は kintone の一覧設定の取り込みと、レコードのコメント機能です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: import kintone view settings and add record comments. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: レコードのコメント / RKintone: record comments

**日本語**
- RKintone(15d2c9b)で、レコードごとにコメントを書けるようになりました。一覧の ID の下のボタンから開き、日時と利用者名が残ります。固定された状態のレコードにも書けます。閲覧のみの利用者は読むだけです。
- API は `rkintone.Records/Comment` です。データの書き出し・読み込みでコメントも移ります。
- 実測: cargo test 全件成功(試験を追加)。実ブラウザで投稿、改行と記号がそのまま文字として出ること、件数の表示を確認しました。
- 限界: 1レコード200件、1件3000バイトまで。コメントの編集と削除はできません。通知と宛先の指定はありません。kintone のコメントの取り込み、CSV への出力はありません。

**English**
- RKintone (15d2c9b) now supports comments on records. Open them from the button under the ID; time and user name are kept. Comments can be added to locked records too. Read-only users can only read.
- The API is `rkintone.Records/Comment`. Data export and import carry comments.
- Measured: all cargo tests pass (a test was added). In a real browser posting, display of line breaks and markup as plain text, and the count were checked.
- Limits: 200 comments per record, 3000 bytes each. Comments cannot be edited or deleted. No notifications or mentions. kintone comments are not imported and CSV omits them.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は kintone の一覧設定の取り込みです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: import kintone view settings. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 kintone の一覧設定も相互変換(RKintone と pl2pl) / kintone view settings convert both ways

**日本語**
- RKintone(c8733fe)は kintone の一覧設定(`/k/v1/app/views.json` の応答)をファイルでも URL でも取り込み、書き出しの ZIP に `views.json` を入れます。pl2pl(73e04d7)は、フォルダー内の一覧設定を `rkintone-import.json` に入れます。
- 取り込める条件は、`=` `!=` `>` `>=` `<` `<=` `like`、値が1つの `in` / `not in` を `and` でつないだものです。それ以外の条件を持つ一覧は、余分なレコードを出さないよう丸ごと取り込まず、注意を出します。並べ替えは1つ目だけです。
- 実測: 両方の cargo test が全件成功。pl2pl で変換した見本を一時の RKintone に取り込み、一覧の絞り込み結果と書き出しを確認しました。
- 未確認: 実際の kintone の応答、書き出した `views.json` の kintone への登録。書き出しの状態の項目コードは「ステータス」固定です。kintone の `like` と RKintone の「含む」は一致の仕方が同じとは確かめていません。

**English**
- RKintone (c8733fe) imports kintone view settings (`/k/v1/app/views.json` response) from a file or by URL and puts `views.json` in the export ZIP. pl2pl (73e04d7) includes view settings found in a folder in `rkintone-import.json`.
- Supported conditions: `=`, `!=`, `>`, `>=`, `<`, `<=`, `like`, and single-value `in` / `not in`, joined with `and`. A view with any other condition is skipped entirely with a warning, so that it never shows extra records. Only the first sort key is used.
- Measured: all cargo tests pass in both. A sample converted by pl2pl was imported into a temporary RKintone and the filtered list and export were checked.
- Unverified: real kintone responses and registering the exported `views.json` in kintone. The exported status field code is fixed as "ステータス". Whether kintone `like` matches the same way as RKintone "contains" was not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の残りの機能(グラフの保存、ホームページビルダーの強化)です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: remaining RKintone features (saved charts, website builder). No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone ホームページビルダー: お知らせと別ページへの移動 / RKintone website builder: news block and moving blocks

**日本語**
- RKintone(6f3684e)に「お知らせ」の部品を足しました。ボタンで今日の日付の項目が一番上に増え、公開ページでは日付と内容を並べます。
- 部品の設定欄の「別のページへ移す」で、部品を別のページの最後へ移せます。
- 実測: cargo test 全件成功。実ブラウザでお知らせの追加、別ページへの移動と元に戻す操作、保存、書き出した HTML を確認しました。
- 限界: お知らせは1部品30件までです。過去分の自動整理、RSS、日付順の自動並べ替えはありません。公開した Web サーバーでの表示は未確認です。

**English**
- RKintone (6f3684e) gains a news block. A button adds an item dated today at the top; the published page lists dates and text.
- "Move to page" in a block's settings moves the block to the end of another page.
- Measured: all cargo tests pass. In a real browser adding news, moving a block and undo, saving and the exported HTML were checked.
- Limits: 30 items per news block. No archiving, RSS or automatic date ordering. Display on a published web server is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の残りの機能(グラフの保存など)と pl2pl です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: remaining RKintone features (such as saved charts) and pl2pl. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: グラフを表に保存 / RKintone: charts kept with sheets

**日本語**
- RKintone(2c4cbba)で、グラフの窓の「表の下に置く」を押すと、グラフが表の下に残るようになりました(1つの表に12個まで)。値を直すと描き直し、行や列の挿入・削除に範囲が追従します。「外す」で消せます。
- 実測: cargo test 全件、数式・グラフの試験が成功。実ブラウザで保存、値の変更の反映、行の挿入での範囲の移動、開き直し、削除を確認しました。
- 限界: Excel への書き出し、印刷、コード出力、テンプレートにはグラフを含めません。グラフの題名・色・大きさは指定できません。絞り込みで隠れた行はグラフからも除きます。

**English**
- In RKintone (2c4cbba), "keep below" in the chart window now keeps a chart under the sheet (up to 12 per sheet). It redraws when values change and its range follows row and column insertion and deletion. "Remove" deletes it.
- Measured: all cargo tests and the formula/chart tests pass. In a real browser keeping, updating on value change, range shift on row insert, reload and removal were checked.
- Limits: charts are not included in Excel export, print, code output or templates. No chart title, color or size settings. Rows hidden by a filter are also left out of the chart.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はグラフの Excel 書き出しや印刷への対応と pl2pl です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: charts in print and Excel export, and pl2pl. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: 保存したグラフを印刷 / RKintone: kept charts are printed

**日本語**
- RKintone(4567830)の印刷で、表の下に置いたグラフを表の後に印刷するようになりました。印刷設定の「表の下のグラフも印刷」で外せます(初期は入)。画面で確認にも出ます。
- 実測: cargo test 全件、数式・グラフの試験が成功。実ブラウザで、印刷の呼び出し(window.print は差し替え)、印刷内容にグラフが入ること・外せること、画面で確認の表示を確かめました。
- 未確認: 実際の紙や PDF への印刷結果、改ページの位置。Excel の書き出しにはグラフを含めません。

**English**
- Printing in RKintone (4567830) now prints the charts kept below a sheet after the table. "Print kept charts" in print settings (on by default) turns it off. The on-screen preview shows them too.
- Measured: all cargo tests and the formula/chart tests pass. In a real browser (with window.print replaced) the print content with and without charts and the preview were checked.
- Unverified: actual paper or PDF output and page break positions. Excel export still omits charts.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はグラフの Excel 書き出しと pl2pl です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: charts in Excel export, and pl2pl. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.

## 2026-12-06 RKintone: レコードの複製 / RKintone: copying records

**日本語**
- レコードの行に「複製 / Copy」ボタンを追加しました。内容(写真・動画を含む)を新しいレコードの入力欄に写し、直してから追加できます。状態が固定されたレコードも複製できます。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで写真と YouTube の URL を持つレコードを複製し、件名だけ変えて追加すると、新しいレコードに同じ写真と動画が入ることを確認。
- 未確認: 実際のマウスやスマートフォンでの操作。写真と動画は同じファイルを 2 件が参照します。

**English**
- Each record row now has a "Copy" button. It fills the new-record form with the record's values (photos and videos included) so you can edit and add. Locked records can be copied too.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser, copying a record with a photo and a YouTube URL, changing only the title and adding it produced a new record with the same photo and video.
- Unverified: operation with a real mouse or phone. Both records refer to the same media file.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining pl2pl items. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.

## 2026-12-06 RKintone: 見出しのクリックで並べ替え / RKintone: sort by clicking headers

**日本語**
- レコード一覧の見出し(ID・状態・各項目)を押すと、昇順 → 降順 → 元の順に切り替わります。数は数として比べ、空欄はいつも後ろです。写真と動画の項目は対象外です。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで金額の昇順・降順・解除、件名、ID の降順と ▲▼ の表示を確認。
- 制限: 画面に読み込んだ先頭 500 件の中だけを並べ替えます。保存した表示の並びは変わりません。実際のマウスやスマートフォンでの操作は未確認です。

**English**
- Clicking a header of the record list (ID, status, fields) cycles ascending, descending and original order. Numbers compare as numbers and blanks always come last. Photo and video columns are excluded.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser: amount ascending, descending and reset, title, ID descending and the arrow marks.
- Limits: only the first 500 loaded records are sorted; saved views are unchanged. Not tried with a real mouse or phone.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining pl2pl items. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.

## 2026-12-06 RKintone サイトビルダー: ご利用の流れ / RKintone website builder: steps block

**日本語**
- ホームページビルダーに「ご利用の流れ」の部品を追加しました。番号つきの手順を、右の欄で追加・並べ替え(↑)・削除でき、見出しと説明は画面の上でも直せます。手順は30件までです。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで部品の追加、手順の追加と並べ替え、保存、書き出し用の HTML(番号つきの一覧)と CSS を確認。
- 未確認: 実際のマウスやスマートフォンでの操作、公開した Web サーバー上での表示。

**English**
- The website builder has a new "Steps" block: a numbered process list whose steps can be added, moved up and removed in the side panel, with titles and text editable on the canvas. Up to 30 steps.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser: adding the block, adding and reordering steps, saving, and the exported HTML (ordered list) and CSS.
- Unverified: a real mouse or phone, and display on a published web server.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.

## 2026-12-06 RKintone: カレンダー表示 / RKintone: calendar view

**日本語**
- 日付の項目があるアプリに、月のカレンダーを追加しました。予定の名前を押すと編集、日付を押すとその日の新しいレコードを書けます。日付の項目が複数あれば選べます。閲覧のみの利用者は見るだけです。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで 2026年12月と2027年1月の曜日の位置、同じ日の複数の予定、検索との連動、日付からの新規入力、予定からの編集を確認し、画面の写しも確認。
- 制限と未確認: 読み込んだ先頭 500 件が対象です。日曜始まりで、祝日は表示しません。閲覧のみの利用者の画面、実際のマウスやスマートフォンでの操作は未確認です。

**English**
- Apps with a date field now have a month calendar. Pressing an entry edits it and pressing a day starts a new record on that date. You can choose among several date fields; read-only users can only view.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser: weekday positions for December 2026 and January 2027, several entries on one day, filtering with the search box, new entry from a day, editing from an entry, plus a screenshot.
- Limits and unverified: covers the first 500 loaded records; weeks start on Sunday and holidays are not shown. The read-only user's screen and a real mouse or phone were not tried.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.

## 2026-12-06 RKintone: サイトを複数の言語・フレームワークで書き出す / RKintone: export a site with several server stacks

**日本語**
- ホームページビルダーの書き出し(ZIP)に、サーバーの雛形を複数選んで入れられるようにしました。選べるのは Python・FastAPI、Rust・axum、Go、PHP です。何も選ばなければ、今までどおり静的ファイルだけです。選ぶと、公開用ファイルは `public/`、雛形は `fastapi/`・`axum/`・`go/`・`php/`、起動の手順は `README.md` に入ります。どれも 127.0.0.1:8080 だけで待ち受け、`nosniff` を付けます。
- 確認: `cargo test` 全件成功(API 19)。ブラウザで ZIP に入るファイルの一覧と README を確認。取り出した雛形を実際に起動し、Go・FastAPI(`/docs` は 404)・axum(リリースビルド)が `public/index.html` を 200 と `nosniff` で返すことを確認。
- 未確認: PHP の雛形(この PC に PHP が無いため実行していません)。Kintone 側のアプリは、取り込んだあとの RKintone のアプリとして従来の「コード出力」(HTML・TypeScript・Python)を使います。
- 次: pl2pl と RKintone の相互変換(RKintone のアプリ → SQL → pl2pl の各スタック)は未着手です。

**English**
- The website builder's ZIP export can now include server code for several stacks at once: Python/FastAPI, Rust/axum, Go and PHP. With none selected the output is the same static files as before. With some selected, the site goes in `public/`, the servers in `fastapi/`, `axum/`, `go/` and `php/`, and `README.md` lists how to start each. All listen on 127.0.0.1:8080 only and send `nosniff`.
- Verified: all `cargo test` pass (19 API). In a browser: the ZIP's file list and README. The extracted servers were started: Go, FastAPI (`/docs` is 404) and axum (release build) each served `public/index.html` with 200 and `nosniff`.
- Unverified: the PHP code (no PHP on this PC). Apps imported from kintone use the existing code output (HTML, TypeScript, Python) once they are RKintone apps.
- Next: conversion between pl2pl and RKintone (RKintone app to SQL to pl2pl's stacks) is not started.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。2026-12-06 19:00 の期限でループは止めました(続けるなら新しい期限をください)。最優先は pl2pl と RKintone/Kintone の相互変換で、RKintone のアプリや書き出しの JSON から SQL(CREATE TABLE と INSERT)を作る `pl2pl rkintone2sql` を足し、`sql2rkintone` と往復して一致を確かめ、そのあと pl2pl の各スタック(axum・Poem・FastAPI など)でアプリにすることです。次に、アプリの「コード出力」へ Rust・Go の選択を足すこと、PHP の雛形の実行確認です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to` and `runo` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. The loop stopped at its 2026-12-06 19:00 deadline (give a new one to continue). Top item: conversion between pl2pl and RKintone/Kintone: add `pl2pl rkintone2sql` that turns an RKintone app or its export JSON into SQL (CREATE TABLE and INSERT), verify a round trip with `sql2rkintone`, then build the app with pl2pl's stacks (axum, Poem, FastAPI and so on). Then add Rust and Go choices to the apps' code output, and run the PHP code. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.

## 2026-12-07 RKintone: アプリの「コード出力」に Rust と Go を追加 / RKintone: Rust and Go in app code output

**日本語**
- アプリの「コード出力」で、Python・FastAPI のほかに Rust・axum と Go(標準ライブラリだけ)のサーバーを選べるようにしました(複数可)。どれも同じ画面(HTML・TypeScript)と同じ Connect 形式の API(`POST /app.Records/List・Save・Delete`)を持ち、127.0.0.1:8000 だけで待ち受けます。レコードは `data.json` に保存し(Python 版のような外部のデータベースは要りません)、必須・数・日付・選択肢の検査と、計算項目(四則・かっこ・round・floor・ceil)も同じ規則です。
- 確認: `cargo test` 全件成功(単体 7・API 19、Rust・Go の出力の一覧を追加)。実際に RKintone で計算項目つきのアプリを作って出力し、Rust(リリースビルド)と Go(WSL)を起動して、同じ試験を両方に行い、結果が一致することを確認: 画面 200、保存・更新・一覧・削除、計算(1000×3×1.1 → 3300)、必須・数・選択肢・未知の項目の 400、見つからない 404、ヘッダーなしと JSON でない場合の 403、別の Host の 403、`nosniff`。
- 違いと制限: 64KiB を超える本文は、Rust では axum の標準の 413(JSON ではない本文)、Go と Python では JSON の 413 です。外部のデータベース(aruaru-db)へ保存するのは Python 版だけです。利用者の認証はありません。複数の人が同時に使う用途は想定していません。

**English**
- The app "code output" can now generate a Rust (axum) server and a Go (standard library only) server besides Python/FastAPI, in any combination. Each serves the same screen (HTML and TypeScript) and the same Connect-style API (`POST /app.Records/List, Save, Delete`) on 127.0.0.1:8000 only. Records are stored in `data.json` (no external database, unlike the Python output), with the same checks (required, numbers, dates, choices) and the same calculated fields (arithmetic, parentheses, round, floor, ceil).
- Verified: all `cargo test` pass (7 unit, 19 API, with a new file-list check for Rust and Go). I created an app with a calculated field in RKintone, generated the code, started the Rust (release build) and Go (WSL) servers and ran the same test on both with identical results: page 200, save, update, list and delete, the calculation (1000 x 3 x 1.1 gives 3300), 400 for missing required, bad number, bad choice and unknown field, 404 for a missing record, 403 without the header or for non-JSON, 403 for another Host, and `nosniff`.
- Differences and limits: a body over 64 KiB gets axum's default 413 (not JSON) in Rust and a JSON 413 in Go and Python. Only the Python output stores into an external database (aruaru-db). There is no user authentication, and concurrent multi-user use is not the goal.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。次は PHP の雛形(サイトの書き出し)の実行確認、pl2pl の VBA の残り、RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。確認不要で進め、毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to` and `runo` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Next: running the PHP code from the site export, the remaining VBA items in pl2pl, and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST. Proceed without asking; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.

## 2026-12-06 RKintone: 初期のマス目の線の ON/OFF と、罫線をマス目に合わせる機能 / Default gridlines and aligning borders

**日本語**
- 追加(Excel の「目盛線」に近い): 表の「マス目の線(初期の線)」のチェックを、表ごとに保存するようにした(`layout.hide_grid`)。OFF にしても、罫線を引いたマスの線は残る。読み込み直しても状態が戻る。
- 追加: 「線をマス目に合わせる」。隣り合うマスの同じ辺で線がくい違っている(例: 左のマスの右は赤い実線、右のマスの左は緑の破線)ところを、線のあるほうにそろえる(両方にあれば選んだマスの線)。「線を選んだ線にそろえる」は、選んだ範囲の線を今選んでいる種類と色に直す。どちらも辺の両側を同じにする。
- 確認: `cargo test` は全件成功(レイアウトの試験に `hide_grid` を追加)。実ブラウザで、くい違った罫線がそろうこと、ON/OFF が保存され読み込み直しても残ること、OFF でも罫線のマスの線が残ることを確認した。
- 制限: 「そろえる」は辺の両側を同じにするだけで、Excel のようにマス目からずれた位置に引いた線(図形の線)を動かすものではない(RKintone の罫線はマスの辺にだけ付く)。xlsx の書き出しで `hide_grid` は引き継がない。

**English**
- Added (like Excel's gridlines option): the "Default gridlines" checkbox is now saved per sheet (`layout.hide_grid`). Turning it off keeps the borders drawn on cells, and the state returns after a reload.
- Added: "Align lines to grid" makes both sides of every shared edge agree where adjacent cells disagree (for example a red solid right edge next to a green dashed left edge): the side that has a line wins, and the selected cell wins if both do. "Restyle lines" rewrites the lines in the selection to the currently chosen style and color. Both write both sides of the edge.
- Verified: `cargo test` passes (the layout test now includes `hide_grid`). In a real browser the mismatched border became uniform, the ON/OFF state was saved and survived a reload, and borders on cells stayed when the default grid was off.
- Limits: aligning only equalizes the two sides of an edge; RKintone borders attach only to cell edges, so there are no free-floating lines to move as in Excel. `hide_grid` is not carried into xlsx export.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。まず今回の CI を確認し、次は xlsx への `hide_grid` の引き継ぎ、`Tab(n)`、RKintone 側の UI 操作対応、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Check this CI first, then carry `hide_grid` into xlsx, `Tab(n)`, RKintone-side UI call support, PHP run check (needs permission). Verify before done, no secrets, no new REST, update four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-06 RKintone: 表示を「WEBサイトビルダー」に変更 / Label renamed to Website builder

**日本語**
- 画面の「ホームページビルダーを開く」を「WEBサイトビルダーを開く / Open the website builder」に変えた。表の画面のリンクとサイト画面のタイトルも「WEBサイトビルダー / Website builder」にそろえた(日本語と英語を並べて表示)。
- 確認: `cargo test` は全件成功(表示文字の変更だけ)。画面を実際に開いての目視は今回していない。直前の罫線の機能(2428a91)の CI は未確認。
- 制限: 文書(README など)の過去の記録には「ホームページビルダー」の名前が残る。

**English**
- The screen label "ホームページビルダーを開く" is now "WEBサイトビルダーを開く / Open the website builder"; the link on the sheet screen and the title of the site screen are "WEBサイトビルダー / Website builder" (Japanese and English side by side).
- Verified: `cargo test` passes (label text only). The pages were not opened visually this time; the CI of the earlier gridline commit (2428a91) is unchecked.
- Limits: older entries in the docs still say "ホームページビルダー".

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。まず RKintone と pl2pl の CI を確認し、次は xlsx への `hide_grid` の引き継ぎ、`Tab(n)`、RKintone 側の UI 操作対応、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Check CI of RKintone and pl2pl first, then carry `hide_grid` into xlsx, `Tab(n)`, RKintone-side UI call support, PHP run check (needs permission). Verify before done, no secrets, no new REST, update four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-06 シャットダウン前: RKintone の「DB 登録・追加登録・削除」の設計(未実装) / Pre-shutdown: DB entry, add and delete for RKintone sites (design only, not built)

**日本語**
- 依頼: WEBサイトビルダーに、データベース(RKintone のアプリ)への登録・追加登録・削除など、普通の WEB サイトに要る機能を載せる。**コードはまだ書いていない**(読んで設計しただけ)。
- 設計(次回の最初の作業): (1) 部品に `entry`(登録フォーム。アプリの項目から入力欄を作る)と `board`(登録データの一覧と削除ボタン)を追加(`src/site.rs` の `Kind`、`src/web/sitecore.js` の描画、設定欄は `src/web/site.js`)。(2) 動作は `sitecore.js` の `bindDatabase(root, call)` 1 つにまとめ、ビルダーの画面では `site.js` の `call` を、書き出したサイトでは `db.js`(同じ関数の文字列)を使う。呼ぶのは既存の Connect の `rkintone.Records/Add`・`List`・`Delete` だけで、新しい REST は作らない。(3) 公開サイトで誰でも書けると危ないので、次の段階で、書き出しに入れるサーバー(Rust・Go)に、許可した操作だけを通す窓口(Add・List・Delete と本文64KiB上限)を付ける。FastAPI・PHP は最後。(4) 試験: ビルダーで登録→一覧に出る→削除、書き出したサイトで同じ操作。
- 現状: `siteFiles(name, content, media, records)` の呼び出しは `site.js:473` の 1 か所。編集画面の描画は `drawCanvas`(`site.js`)。
- 確認: ループは 12/7 13:00 を待たずに止めた(所有者のシャットダウン)。直前の commit(RKintone 1535a7b と文書 431938c、pl2pl 側の文書)は push と VPS 反映済み。罫線機能の CI は未確認。

**English**
- Request: give the website builder the features a normal site needs against the database (an RKintone app): register, add more, delete. **No code was written yet** (only reading and design).
- Design (first task next time): (1) add `entry` (a form built from the app's fields) and `board` (the stored data with delete buttons) blocks (`Kind` in `src/site.rs`, rendering in `src/web/sitecore.js`, settings in `src/web/site.js`). (2) Put the behavior in one function `bindDatabase(root, call)` in `sitecore.js`: the builder passes `site.js`'s `call`; exported sites ship `db.js` (the same function as text). Only existing Connect calls `rkintone.Records/Add`, `List` and `Delete` are used; no new REST. (3) A public site must not let anyone write anything, so the next stage adds, to the exported Rust and Go servers, a gate that passes only those operations with a 64 KiB body limit; FastAPI and PHP last. (4) Tests: in the builder add, see it listed, delete; the same on an exported site.
- State: `siteFiles(name, content, media, records)` has one caller (`site.js:473`); the editor draws in `drawCanvas` (`site.js`).
- Status: the loop was stopped before 12/7 13:00 because the owner is shutting down. The last commits (RKintone 1535a7b with docs 431938c, plus the pl2pl-side docs) are pushed and deployed to the VPS. The CI of the gridline commit is unchecked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾「シャットダウン前」を読んでください。まず RKintone と pl2pl の CI を確認し、次に RKintone のサイトビルダーへ `entry`(登録フォーム)と `board`(一覧と削除)の部品を、`bindDatabase` と既存の Connect(`Records/Add・List・Delete`)で実装し、ビルダーで登録・一覧・削除を実ブラウザで確認してください。そのあと書き出しサーバーの窓口、xlsx への `hide_grid` の引き継ぎ、`Tab(n)`、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo` and read "シャットダウン前" at the end of `runo/PORTING.md`. Check the CI of RKintone and pl2pl, then build the `entry` and `board` blocks in the RKintone site builder with `bindDatabase` and the existing Connect calls (`Records/Add`, `List`, `Delete`), verifying add, list and delete in a real browser. Then the export-server gate, carrying `hide_grid` into xlsx, `Tab(n)`, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-07 RKintone: サイトビルダーに登録・一覧・削除の部品 / Entry form and data list with delete in the site builder

**日本語**
- 追加: WEBサイトビルダーの部品に「登録フォーム(`entry`)」と「登録データの一覧と削除(`board`)」。右の欄でアプリを選ぶと、フォームの入力欄(文字・数・日付・選択肢、必須は必須のまま)と、一覧の列がアプリの項目から作られる。登録すると一覧に出て、削除ボタンで消せる(確認の質問つき)。写真・動画・自動計算の項目は出さない。
- 作り: 動きは `bindDatabase(root, call)` 1 つ(`src/web/sitecore.js`)。ビルダーの画面では既存の Connect(`Records/Add`・`List`・`Delete`)を、書き出したサイトでは同じ関数を文字にした `db.js`(同じ origin の Connect を呼ぶ)を使う。新しい REST は作っていない。書き出しの各ページに `db.js` を読み込む。
- 確認: 実ブラウザで、アプリ(必須の文字・数・選択肢)とサイトを用意し、フォームから登録→一覧に出る→削除→サーバー側の `Records/List` と一致、必須が空だと登録できない(ブラウザの検査)、を確認した。書き出しに `db.js` が入り、構文が正しいことを確認した。`cargo test` は全件成功(部品を保存できる試験を追加)。
- 制限(重要): **書き出したサイトで登録・削除が動くには、同じ origin で `rkintone.Records/Add・List・Delete` を受けるサーバーが要る。** それを公開で誰にでも開くと、誰でも書き換えられるので、許可した操作だけを通す窓口(書き出しサーバー側、Rust・Go から)は次の段階。いまは書き出し側のサーバーは未対応で、動作確認はビルダーの画面だけ。編集(更新)の部品と、検索・ページ分けも未実装。

**English**
- Added: the website builder now has "Entry form" (`entry`) and "Data list with delete" (`board`) blocks. Choose an app in the right panel and the form inputs (text, number, date, choice; required stays required) and the list columns are built from the app's fields. Submitting adds a record, the list updates, and a delete button removes one (with a confirm). Photo, video and calc fields are left out.
- How: the behavior is one function, `bindDatabase(root, call)` (`src/web/sitecore.js`). The builder uses the existing Connect calls (`Records/Add`, `List`, `Delete`); an exported site ships the same function as `db.js` (calling the same-origin Connect). No new REST. Every exported page loads `db.js`.
- Verified: in a real browser I made an app (required text, number, choice) and a site, then added a record from the form, saw it in the list, deleted it, matched the server-side `Records/List`, and confirmed a required field blocks an empty submit. The export includes `db.js` with valid syntax. `cargo test` passes (a test that blocks can be saved was added).
- Limits (important): **for registration and deletion to work on an exported site, a server on the same origin must accept `rkintone.Records/Add`, `List` and `Delete`.** Opening that publicly would let anyone rewrite the data, so a gate that passes only the allowed operations (in the exported Rust and Go servers) is the next stage. Export-side servers are not done; the behavior is verified only in the builder. Edit (update), search and paging are not built.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。まず CI を確認し、次に RKintone の書き出しサーバー(Rust・Go)へ、許可した操作だけ(`Records/Add・List・Delete`、本文64KiB上限、127.0.0.1)を通す窓口を付け、書き出したサイトで登録・一覧・削除を実測してください。そのあと編集(更新)の部品、検索、xlsx への `hide_grid` の引き継ぎ、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Check CI, then add to the exported Rust and Go servers a gate that passes only the allowed operations (`Records/Add`, `List`, `Delete`, 64 KiB body limit, 127.0.0.1), and measure add, list and delete on an exported site. Then the edit (update) block, search, carrying `hide_grid` into xlsx, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-07 書き出しサーバーの窓口(Rust・Go)・version-control の数え方の修正・RACCESS の依頼の記録 / Export gate, scanner fix, RACCESS request

**日本語**
- 完了: 書き出したサイトの Rust(axum)・Go のサーバーに、`/rkintone.Records/{method}` の窓口を付けた。受けるのは `Add`・`List`・`Delete` だけ(`Update` などは 404)。`x-rkintone: 1` ヘッダーと JSON の content-type が要り、本文は 64KiB まで(超えると 413)。値は項目の定義(必須・数・日付・選択肢・未知の項目)で検査し、`data/db.json`(公開フォルダーの外)に保存する。FastAPI・PHP は未対応で、選ぶと README に「動かない」と出す。サーバーを選ばない書き出しでは `db.json` を出さない(データが公開されないように)。
- 確認: 書き出した Rust と Go のサーバーを実際に起動し、同じ試験で同じ結果になった(登録200・一覧・削除200、必須の欠け・数でない・選択肢外・日付の誤り・未知の項目は 400、未許可の操作と未知のアプリは 404、ヘッダーなし 403、text/plain 415、70KB の本文 413、ページと nosniff)。ビルダーの書き出しが `data/db.json` を出すことも実ブラウザで確認した。Go は WSL で実行。
- 制限: これは書き込みを許す窓口なので、公開するときは前に Web サーバーを置いて相手を絞る(README にも書いた)。認証・編集(更新)・検索は未実装。
- version-control の通知「REST風ルート +1(RKintone の `/{service}/{method}`)」は誤検出だった。これは Connect の入口 `POST /<パッケージ>.<Service>/<Method>` をまとめて受ける 1 本。数え方を直し(`94c9a93`、試験46件成功)、VPS も更新した。窓口の `/rkintone.Records/{method}` も同じ形で、`rkintone.Records` と点を含むので Connect として数えられる。
- 依頼の記録(未着手、次の作業): 新しいリポジトリ **RACCESS**(Microsoft Access と互換性のある DB アプリ)。(1) 構成は Rust+RPoRea、または Poem+HTML5・CSS3・TypeScript・Bootstrap。保存先は、あとから切り替えられる MongoDB か aruaru-db(必要なリポジトリ・言語・フレームワークは足す)。(2) Web アプリの利用開始時に、データベースを自動で作り、名前も既定の名前を自動登録し、あとで変更できる。変更・削除・バックアップができ、バックアップは Google ドライブへの保存と、Gmail・Outlook メールへの添付ができる。(3) すでにデータベースを自動作成している場合は、データベース名を表示し、名前の編集と、中身の表示・編集・削除ができる。(4) **RKintone と RACCESS は、名前だけが違う同じものとして、互いに補い合うハイブリッドにする。どちらかを更新したら、もう一方も同じに直す**(kintone の側は改造できない)。
- RACCESS の設計メモ: 共有する部分を 1 つの土台にし、名前(RKintone と RACCESS)だけを差し替えて両方を作る形が確実。Access の互換は、まず表・クエリ・フォーム・レポートの考え方、CSV・xlsx・SQL の取り込みと書き出し、VBA は `pl2pl vba2py` に頼る。`.accdb` を直接読み書きできるかは未調査。Google ドライブ・Gmail・Outlook は、利用者本人の認証(OAuth)が要るので、鍵やトークンは書かず、許可の流れだけを作る。**新しい GitHub のリポジトリを作る前に、土台の共有のしかた(同じリポジトリの別名か、別リポジトリへの自動同期か)をユーザーに確認する。**

**English**
- Done: the exported Rust (axum) and Go servers now have a gate on `/rkintone.Records/{method}` that accepts only `Add`, `List` and `Delete` (anything else is 404). It needs the `x-rkintone: 1` header and a JSON content type, the body is capped at 64 KiB (413 above that), values are validated against the field definitions (required, number, date, choice, unknown fields), and data is stored in `data/db.json` outside the public folder. FastAPI and PHP are not supported yet and the README says so. A static-only export does not write `db.json`, so the data is never public.
- Verified: I started the exported Rust and Go servers and ran the same test against both with identical results (add 200, list, delete 200; missing required, non-number, non-option, bad date and unknown field 400; unsupported operation and unknown app 404; no header 403; text/plain 415; a 70 KB body 413; the page and nosniff). A real browser also confirmed that the builder's export writes `data/db.json`. Go ran in WSL.
- Limits: this gate allows writes, so put a web server in front and limit who can reach it (also in the README). Authentication, edit (update) and search are not built.
- The version-control notice "REST-like route +1 (RKintone `/{service}/{method}`)" was a false positive: it is the single route that receives every Connect call `POST /<package>.<Service>/<Method>`. I fixed the counting (`94c9a93`, 46 tests pass) and updated the VPS. The gate's `/rkintone.Records/{method}` has the same Connect shape (a dotted package) and is counted as Connect.
- Request recorded (not started, next job): a new repository **RACCESS** (a database app compatible with Microsoft Access). (1) Stack: Rust + RPoRea, or Poem + HTML5, CSS3, TypeScript and Bootstrap; storage switchable later between MongoDB and aruaru-db (add whatever repositories, languages and frameworks are needed). (2) When the web app is first used it creates a database automatically with a default name registered automatically, which can be changed later; change, delete and backup are available, and backups can be saved to Google Drive and attached to Gmail or Outlook mail. (3) If a database was already created automatically, show its name and allow renaming plus viewing, editing and deleting its contents. (4) **RKintone and RACCESS are one hybrid that complements each other, differing only in name: when either is updated, the other is updated to match** (kintone itself cannot be modified).
- RACCESS design notes: the reliable way is one shared core with only the names (RKintone vs RACCESS) swapped to build both. Access compatibility starts with tables, queries, forms and reports, CSV, xlsx and SQL import and export, and VBA through `pl2pl vba2py`; reading and writing `.accdb` directly is not researched. Google Drive, Gmail and Outlook need the user's own OAuth consent, so no keys or tokens are written and only the consent flow is built. **Before creating the new GitHub repository, ask the user how to share the core (a renamed copy in one repository, or automatic sync between two repositories).**

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。まず CI を確認し、次に RACCESS を始めます。最初にユーザーへ「RKintone と RACCESS の共通の土台を、同じリポジトリの別名にするか、2 つのリポジトリを自動で同期するか」を確認し、答えが出たら、新しいリポジトリ RACCESS を作って、自動作成される既定名のデータベース、名前の変更・削除・バックアップ(Google ドライブ・Gmail・Outlook の添付は利用者の認証が要る)、既存データベースの名前表示と中身の表示・編集・削除を作ります。そのあと RKintone の書き出しサーバー(FastAPI・PHP)の窓口、編集の部品、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. Check CI, then start RACCESS. First ask the user whether the shared core of RKintone and RACCESS should be a renamed copy in one repository or two repositories synced automatically; once answered, create the new RACCESS repository with the automatically created default-named database, rename, delete and backup (Google Drive, Gmail and Outlook attachments need the user's own consent), and name display plus view, edit and delete of an existing database's contents. Then the FastAPI and PHP gates for RKintone export servers, the edit block, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-07 RACCESS = RKintone の別名(同じリポジトリ)と、データベースの自動名・変更・バックアップ / RACCESS as a name of the same repository, and database naming and backup

**日本語**
- 決定(ユーザー): RKintone と RACCESS は**同じリポジトリの別名**にする。新しい GitHub リポジトリは作らない。同じコードから、名前だけが違う 2 つの実行ファイル(`rkintone`・`raccess`)を作る。どちらを更新しても、もう一方も同時に同じになる(同じコードなので自動)。
- 実装: `Cargo.toml` に同じ `src/main.rs` から作る `[[bin]]` を 2 つ。`raccess` の名前で起動すると、画面の「RKintone」が「RACCESS」になり、既定のデータベース名も「RACCESS データベース」になる(中身は同じ)。名前は `set_brand` で決め、画面の HTML に起動時に差し込む。
- データベース: 初回に既定の名前(「RKintone データベース」/「RACCESS データベース」)を自動で付ける。すでにデータがある保存先は、起動時に名前だけが付く(中身は変えない)。新しい `rkintone.Database/Get`(名前と、アプリ・レコード・表・サイト・テンプレートの数)・`Rename`(1〜80文字)・`Clear`(いまの名前を打ち込んだときだけ中身を全部消す)を Connect に追加(新しい REST はない)。トップ画面に「データベース / Database」の欄: 名前の表示と変更、中身の数、バックアップのダウンロード、Gmail・Outlook の新規メール画面と Google ドライブを開くリンク、中身をすべて消す(名前の入力が要る)。中身の表示・編集・削除は、これまでのアプリ・レコードの画面でできる。
- 確認: `cargo test` は全件成功(名前の自動付け・変更・拒否・消去の試験を追加)。実ブラウザで、既定の名前が自動で付くこと、名前の変更がサーバーに残ること、違う名前だと消せないこと、正しい名前で中身が 0 になることを確認。`raccess` を実際に起動して、画面の題名・見出しが RACCESS になり、既定名が「RACCESS データベース」になることを確認した。
- 制限(正直に): **メールへの添付と Google ドライブへの保存は自動ではない**。ダウンロードしたファイルを、利用者ご自身のアカウントで添付・アップロードする(自動で送るには利用者の認証(OAuth)が要り、鍵を持たないため)。**MongoDB・aruaru-db への切り替え、Rust+RPoRea / Poem+TypeScript+Bootstrap の画面、Microsoft Access(`.accdb`)との互換は未着手**。いまの保存先は JSON ファイルのまま。`cargo` が同じファイルを 2 つの実行ファイルに使うため、ビルドのたびに警告が 1 つ出る。

**English**
- Decision (user): RKintone and RACCESS are **names of the same repository**; no new GitHub repository is created. The same code builds two executables that differ only in name (`rkintone` and `raccess`). Updating either updates both, because it is one codebase.
- Built: `Cargo.toml` has two `[[bin]]` targets from the same `src/main.rs`. Started as `raccess`, the page text "RKintone" becomes "RACCESS" and the default database name becomes "RACCESS データベース" (everything else is identical). The name is set with `set_brand` and substituted into the page HTML at serve time.
- Database: on first start a default name ("RKintone データベース" / "RACCESS データベース") is set automatically; an existing store just gets a name at startup (contents untouched). New Connect calls `rkintone.Database/Get` (name plus counts of apps, records, sheets, sites, templates), `Rename` (1 to 80 characters) and `Clear` (deletes everything only when the current name is typed); no new REST. The top page has a "Database" section: show and change the name, the counts, a backup download, links to open a new Gmail or Outlook message and Google Drive, and delete all contents (requires typing the name). Viewing, editing and deleting the contents is done in the existing app and record screens.
- Verified: `cargo test` passes (a test for default naming, rename, rejection and clearing was added). In a real browser: the default name appears automatically, a rename persists on the server, a wrong name cannot clear, and the right name empties the database. I started `raccess` for real: the page title and heading say RACCESS and the default name is "RACCESS データベース".
- Limits (honest): **attaching to mail and saving to Google Drive is not automatic**: the user attaches or uploads the downloaded file with their own account (automatic sending would need the user's OAuth consent, and no keys are held). **Switching to MongoDB or aruaru-db, Rust+RPoRea or Poem+TypeScript+Bootstrap front ends, and Microsoft Access (`.accdb`) compatibility are not started.** Storage is still a JSON file. Cargo prints one warning per build because two targets share one file.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ、`raccess` の実行ファイル)で、新しいリポジトリは作りません。まず CI を確認し、次に、保存先を切り替えられる形(JSON ファイル・MongoDB・aruaru-db。Rust の trait で分ける)と、Access 互換(表・クエリ・フォーム・レポート、CSV・xlsx・SQL の取り込みと書き出し、`.accdb` の調査)を、小さく実測しながら進めてください。あとは RKintone の書き出しサーバー(FastAPI・PHP)の窓口、編集の部品、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository, the `raccess` executable); no new repository. Check CI, then work in small measured steps on a switchable storage layer (JSON file, MongoDB, aruaru-db, split by a Rust trait) and Access compatibility (tables, queries, forms, reports, CSV, xlsx and SQL import and export, and research on `.accdb`). Then the FastAPI and PHP gates for export servers, the edit block, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-07 RACCESS: Microsoft Access(.accdb・.mdb)の取り込み / Importing Microsoft Access files

**日本語**
- 調査(英語・日本語): Access のファイルを純 Rust で読める部品 `jetdb`(Access 97〜2019、パスワード付き .accdb も可、保存済みクエリの SQL・VBA のソース・フォーム/レポートの部品も読める。読み取り専用)がある。mdbtools は旧い .mdb 向け、Jackcess(Java)は書き込みもできるが Java が要る。そこで `jetdb` を使う(外のプログラムは呼ばない)。
- 追加: `rkintone.Access/Import`(Connect。新しい REST はない)と、トップ画面の「Microsoft Access から取り込む」。表がアプリに、行がレコードになる(元のファイルは変えない)。型の対応: 数・通貨・小数・実数・長整数 → 数、日付/時刻 → 日付(時刻は捨てて報告)、はい/いいえ → 選択肢(はい・いいえ)、文字・メモ・GUID → 文字(16KiB で切る)。添付・OLE・複雑な型は移さず報告。1 つの表は 20,000 行まで、項目は 200 まで。保存済みのクエリの SQL と VBA のソースは、取り込まずに画面へ表示する(VBA は `pl2pl vba2py` で Python にできる)。
- 確認: `cargo test` は全件成功(日付の変換・項目コード・Access でないファイルの拒否・API が拒否して何も変えないこと)。実ブラウザで、Access でないファイルを選ぶと「Access のファイルを開けません」と断られ、アプリが増えないことを確認した。
- **未確認(正直に)**: 手元に本物の .accdb・.mdb が無いため、**実際の Access のファイルでの取り込みは確認できていない**。型の対応と行の読み取りは `jetdb` の仕様に基づく。次は、利用者の Access のファイル(または公開の見本)で実測する。フォーム・レポート・マクロ・リレーションの取り込みと、RKintone から Access への書き出しは未着手。

**English**
- Research (English and Japanese): `jetdb` is a pure Rust crate that reads Access files (Access 97 to 2019, password-protected .accdb too, plus saved query SQL, VBA source and form and report controls; read-only). mdbtools targets older .mdb files; Jackcess (Java) can write but needs Java. So `jetdb` is used (no external program is called).
- Added: `rkintone.Access/Import` (Connect; no new REST) and "Import from Microsoft Access" on the top page. Tables become apps and rows become records (the original file is not changed). Type mapping: number, currency, decimal, double and long integer become number; date and time become date (the time is dropped and reported); yes/no becomes a choice (はい / いいえ); text, memo and GUID become text (cut at 16 KiB). Attachments, OLE and complex types are not moved and are reported. At most 20,000 rows per table and 200 fields. Saved query SQL and VBA source are shown on screen, not imported (VBA can become Python with `pl2pl vba2py`).
- Verified: `cargo test` passes (date conversion, field codes, refusing a non-Access file, and the API refusing without changing anything). In a real browser, choosing a non-Access file shows "could not open the Access file" and no app is added.
- **Unverified (honest)**: there is no real .accdb or .mdb on this machine, so **an import from a real Access file has not been checked**; the type mapping and row reading rely on `jetdb`'s documented behavior. Next: measure with the user's Access file (or a public sample). Importing forms, reports, macros and relationships, and exporting from RKintone to Access, are not started.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ)です。まず CI を確認し、本物の Access ファイル(利用者が用意したもの、または公開の見本。ダウンロードは許可を取ってから)で `Access/Import` を実測して、型の対応と行数を確かめてください。そのあと、Access のクエリ(SQL)を RKintone の一覧の条件へ、フォーム・レポートの取り込み、保存先の切り替え(JSON・MongoDB・aruaru-db)、書き出しサーバー(FastAPI・PHP)の窓口、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository). Check CI, then measure `Access/Import` on a real Access file (one the user provides, or a public sample; ask permission before downloading) to confirm the type mapping and row counts. Then Access queries (SQL) into RKintone list conditions, form and report import, the switchable storage (JSON, MongoDB, aruaru-db), the FastAPI and PHP gates for export servers, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-07 書き出しサーバー: FastAPI にも登録・一覧・削除の窓口 / FastAPI gate for the export server

**日本語**
- 追加: 書き出したサイトの Python・FastAPI のサーバーにも、Rust・Go と同じ窓口(`/rkintone.Records/{method}`、`Add`・`List`・`Delete` だけ)を付けた。ヘッダー `x-rkintone: 1` と JSON、本文 64KiB まで(読みながら数え、超えたら 413)、値は項目の定義で検査し、`data/db.json` に保存する。書き出しの README も、Rust・Go・FastAPI のどれかを選べば動く(PHP は未対応)と書くようにした。
- 確認: 書き出した FastAPI のサーバーを uvicorn で実際に起動し、Rust・Go と同じ試験を行って、同じ結果になった(登録・一覧・削除 200、必須の欠け・数でない・選択肢外・日付の誤り・未知の項目 400、未許可の操作と未知のアプリ 404、ヘッダーなし 403、text/plain 415、70KB の本文 413、ページと nosniff)。`cargo test` は全件成功。
- 制限: PHP は未対応のまま(PHP が手元に無く、導入は許可が要る)。認証・編集(更新)・検索は未実装。公開するときは前に Web サーバーを置いて相手を絞る。

**English**
- Added: the exported Python FastAPI server now has the same gate as Rust and Go (`/rkintone.Records/{method}`, only `Add`, `List` and `Delete`): the `x-rkintone: 1` header and JSON, a 64 KiB body cap (counted while reading; 413 above it), values validated against the field definitions, and storage in `data/db.json`. The export README now says Rust, Go or FastAPI works (PHP does not).
- Verified: I started the exported FastAPI server under uvicorn and ran the same test as for Rust and Go with identical results (add, list, delete 200; missing required, non-number, non-option, bad date and unknown field 400; unsupported operation and unknown app 404; no header 403; text/plain 415; a 70 KB body 413; the page and nosniff). `cargo test` passes.
- Limits: PHP is still unsupported (no PHP here, and installing it needs permission). Authentication, edit (update) and search are not built. When publishing, put a web server in front and limit who can reach it.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ)です。期限は 2026-12-07 15:00。まず CI を確認し、次に、編集(更新)の部品、保存先を切り替えられる形(JSON・MongoDB・aruaru-db を Rust の trait で分ける)、Access のクエリ(SQL)の取り込み、本物の Access ファイルでの `Access/Import` の実測(ファイルの用意かダウンロードの許可が要る)、PHP の窓口と実行確認(許可が必要)に進みます。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository). Deadline 2026-12-07 15:00. Check CI, then the edit (update) block, a switchable storage layer (JSON, MongoDB, aruaru-db behind a Rust trait), Access query (SQL) import, measuring `Access/Import` on a real Access file (needs a file or permission to download), and the PHP gate and run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-07 サイトビルダー: 登録データの編集(更新) / Editing (updating) records from the site blocks

**日本語**
- 追加: 一覧(`board`)の各行に「編集」ボタン。押すと、同じアプリの登録フォーム(`entry`)にその行の値が入り、ボタンが「更新する」、「やめる」が出る。更新すると `rkintone.Records/Update`(ビルダーでは版の番号つき)で保存し、一覧が直る。「やめる」で元に戻る。
- 書き出したサイトの窓口(Rust・Go・FastAPI)にも `Update` を足した(同じ検査: 必須・数・日付・選択肢・未知の項目。存在しない番号は 404、`id` か `values` が無ければ 400)。Add と Update の検査は 1 つの関数にまとめた。
- 確認: 3 つのサーバーを実際に起動して同じ試験を行い、同じ結果になった(更新 200、必須の欠け・選択肢外 400、存在しない番号 404、`id` なし 400、更新のあとも追加と一覧が正しい)。実ブラウザで、編集ボタン→フォームに値が入る→更新→一覧が直る→サーバーの値と版が一致、やめるで元に戻ることを確認。`cargo test` は全件成功。
- 制限: 書き出したサーバーには版の番号による衝突検出はない(最後に保存した人の値になる)。認証・検索・ページ分けは未実装。PHP は未対応。

**English**
- Added: each row of the list (`board`) has an "Edit" button. It fills the entry form (`entry`) of the same app with that row, the button becomes "Update" and a "Cancel" appears. Saving calls `rkintone.Records/Update` (with the revision number in the builder) and the list refreshes; "Cancel" restores the form.
- The exported gates (Rust, Go, FastAPI) also accept `Update` (same validation: required, number, date, choice, unknown fields; an unknown id is 404, a missing `id` or `values` is 400). Validation for Add and Update is one shared function.
- Verified: I started all three servers and ran the same test with identical results (update 200; missing required and a bad choice 400; unknown id 404; no `id` 400; add and list stay correct after an update). In a real browser: Edit fills the form, Update refreshes the list, the server value and revision match, Cancel restores the form. `cargo test` passes.
- Limits: the exported servers have no revision-based conflict detection (the last save wins). Authentication, search and paging are not built. PHP is unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ)です。期限は 2026-12-07 15:00。まず CI を確認し、次に、保存先を切り替えられる形(JSON・MongoDB・aruaru-db を Rust の trait で分ける)、Access のクエリ(SQL)の取り込み、一覧の検索とページ分け、本物の Access ファイルでの `Access/Import` の実測(ファイルの用意かダウンロードの許可が要る)、PHP の窓口(許可が必要)に進みます。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository). Deadline 2026-12-07 15:00. Check CI, then the switchable storage layer (JSON, MongoDB, aruaru-db behind a Rust trait), Access query (SQL) import, search and paging for the list, measuring `Access/Import` on a real Access file (needs a file or permission to download), and the PHP gate (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.

## 2026-12-07 サイトビルダー: 一覧の検索欄 / Search box on the board

**日本語**
- 追加: 一覧(`board`)の上に「検索 / Search」欄。入力した語を含まない行を、画面内で隠す(大小文字は区別しない)。サーバーには問い合わせない。登録・更新・削除で一覧を描き直したときも、絞り込みは保たれる。ビルダーの画面と書き出したサイトの `db.js` で同じ関数 `bindDatabase` を使う。
- 実測: `cargo test` 成功(11+22)。実ブラウザで、2 行の表に「ban」と入力すると、`apple` の行だけが隠れ `banana` は残ることを確認。
- 未確認・制限: 書き出したサイトでの検索の実行、ページ分け(ページ送り)は未実装。一覧は最大 500 件まで読み込み、その範囲での絞り込みになる。

**English**
- Added: a "検索 / Search" box above each board; rows not containing the typed text (case-insensitive) are hidden in the page, with no server call. The filter survives redraws after add, update and delete. The builder and exported sites share `bindDatabase`.
- Measured: `cargo test` passes (11+22). In a real browser, typing "ban" into a two-row table hid `apple` and kept `banana`.
- Unverified / limits: running the search in an exported site; paging is not implemented. The board loads at most 500 records, so filtering covers that range.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、保存先の切り替え(JSON・MongoDB・aruaru-db を Rust の trait で分ける)、Access のクエリ(SQL)の取り込み、ページ分け、本物の Access ファイルでの実測(ファイルの用意が要る)、PHP の窓口(許可が要る)。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: switchable storage (JSON, MongoDB, aruaru-db behind a Rust trait), Access queries (SQL), paging, a real Access file measurement (needs a file), the PHP gate (needs permission). Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.

## 2026-12-07 保存先の切り替えの土台(Backend trait) / Storage backend trait

**日本語**
- 追加: `store::Backend`(`load` / `save` / `name`)。データ全体の置き場所をこの trait の後ろに分けた。標準は `JsonFile`(従来どおり、一時ファイルに書いてから置き換える)。`Store::with_backend` で別の置き場所を渡せる。保存に失敗した変更を反映しない動きは変えていない。
- 実測: `cargo test` 成功(11 + 23)。メモリ上の別実装で、保存の内容が渡り、開き直すと同じアプリが読めることを試験。既存の 22 件は変更なしで成功。
- 未実装・未確認: MongoDB と aruaru-db の実装(クレートの追加と、実サーバーでの確認が要る)、起動時に保存先を選ぶ設定、写真・動画の置き場所の切り替え(今は JSON ファイルの隣のフォルダーのまま)。

**English**
- Added: `store::Backend` (`load` / `save` / `name`). Whole-data persistence now sits behind this trait; the default `JsonFile` behaves as before (temp file then rename). `Store::with_backend` accepts another backend. A failed save still leaves the change unapplied.
- Measured: `cargo test` passes (11 + 23). A test with an in-memory backend checks that saved text reaches it and that reopening reads the same app. The existing 22 tests pass unchanged.
- Not done / unverified: MongoDB and aruaru-db backends (need a crate and a real server), a startup option to choose the backend, and switching where photos and videos live (still beside the JSON file).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、起動時に保存先を選ぶ設定、aruaru-db 用の Backend(実サーバーでの確認が要る)、MongoDB(クレート追加の確認)、Access のクエリ取り込み、ページ分け。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo`, read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: a startup option to choose the backend, an aruaru-db Backend (needs a real server), MongoDB (confirm adding a crate), Access query import, paging. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.

## 2026-12-07 起動時の保存先の選択(RKINTONE_STORAGE) / Choosing the storage at startup

**日本語**
- 追加: 環境変数 `RKINTONE_STORAGE`(空か `json` が標準)。`Store::open_named` が名前から保存先を選ぶ。`mongodb` と `aruaru-db` は、まだ作っていないので、黙って JSON に切り替えず、起動をエラーで止めて知らせる。知らない名前も同じ。
- 実測: `cargo test` 成功(11 + 24)。実際に `RKINTONE_STORAGE=mongodb` で起動すると `not implemented yet (available: json)` で終了することを確認。
- 未実装: MongoDB・aruaru-db の Backend 本体(クレートの追加と実サーバーでの確認が要る)。

**English**
- Added: env var `RKINTONE_STORAGE` (empty or `json` is the default). `Store::open_named` picks the backend by name. `mongodb` and `aruaru-db` are not built yet, so startup fails with a clear error instead of silently falling back to JSON; unknown names fail too.
- Measured: `cargo test` passes (11 + 24). Starting the real binary with `RKINTONE_STORAGE=mongodb` exits with `not implemented yet (available: json)`.
- Not done: the MongoDB and aruaru-db backends themselves (need a crate and a real server).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、aruaru-db 用 Backend(実サーバーが要る)、MongoDB(クレート追加の確認)、Access のクエリ取り込み、ページ分け。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: an aruaru-db Backend (needs a real server), MongoDB (confirm adding a crate), Access query import, paging. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.

## 2026-12-07 サイトビルダー: 一覧のページ分け / Paging on the board

**日本語**
- 追加: 一覧(`board`)を 20 件ずつ表示し、「前へ / 次へ」と「ページ / 全ページ(件数)」を出す。20 件以内なら送り欄は隠れる。検索で絞り込んだ結果にもページ分けが効き、検索語を変えると 1 ページ目に戻る。画面内の処理で、ビルダーと書き出したサイトの `db.js` で同じ関数を使う。
- 実測: 実ブラウザで 45 行の表を試験。1 ページ目=20 行(`item1` から)・「1 / 3(45)」、次へで `item21`、もう一度で 5 行(`item41` から)と「次へ」が無効、「item4」で絞ると 7 行(`item4`・`item40`〜`item45`)で送り欄が隠れた。`cargo test` 成功。
- 制限: 読み込みは最大 500 件のまま(それ以上は表示されない)。書き出したサイトでの実行は未確認。

**English**
- Added: boards show 20 rows per page with Prev / Next and "page / pages (count)"; the pager hides when 20 rows or fewer fit. Paging applies to search results, and changing the search term returns to page 1. It is in-page code shared by the builder and the exported `db.js`.
- Measured: a real browser with a 45-row table: page 1 shows 20 rows from `item1` with "1 / 3(45)"; Next shows `item21`; again shows 5 rows from `item41` with Next disabled; searching "item4" gives 7 rows and hides the pager. `cargo test` passes.
- Limits: loading is still capped at 500 records; running it in an exported site is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、Access のクエリ取り込み、aruaru-db・MongoDB の Backend(実サーバー・クレート追加の確認が要る)、書き出したサイトでの検索とページ分けの実行確認。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: Access query import, aruaru-db / MongoDB backends (need a real server or a crate), running search and paging in an exported site. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.

## 2026-12-07 Access のクエリを保存済み一覧にする / Access queries to saved views

**日本語**
- 追加: `access_query::to_view`。Access のクエリの SQL のうち、`SELECT … FROM 表 [WHERE 条件 AND 条件…] [ORDER BY 1 項目 [DESC]]` だけを、その表のアプリの保存済み一覧(絞り込み+並べ替え)にする。条件は `= <> > >= < <=` と `LIKE '*語*'`(部分一致)。`Access/Import` が表を取り込むとき、変換できたクエリを一覧として足し、できなかったものは理由つきで `notes` に残す(SQL は従来どおり `queries` に返す)。
- 取り込まないもの(理由を返す): 結合・集計(GROUP BY・HAVING)・UNION・DISTINCT・TOP・OR・括弧・複数の表・複数の並べ替え・`'a*'` のような前方一致の LIKE・SELECT 以外。取り込んでいない表や項目を使うクエリも一覧にしない。
- 実測: `cargo test` 成功(ライブラリ 13 件・api 24 件)。`to_view` は、変換できる形と、できない 6 通りの形を試験した。
- **未確認**: 本物の Access ファイルでの通し(ファイルが無い)。jetdb の `query_to_sql` が実際に出す SQL の書き方(括弧や名前の囲み)が、ここで想定した形と一致するかは確かめていない。一致しない場合は「取り込まない」側に倒れる。

**English**
- Added: `access_query::to_view`. Of the SQL in an Access query, only `SELECT … FROM table [WHERE cond AND cond …] [ORDER BY one column [DESC]]` becomes a saved view (filters plus sort) of that table's app. Conditions: `= <> > >= < <=` and `LIKE '*word*'` (contains). When `Access/Import` imports tables it adds convertible queries as views and records the others in `notes` with a reason (the SQL is still returned in `queries`).
- Not imported (with a reason): joins, aggregates (GROUP BY, HAVING), UNION, DISTINCT, TOP, OR, parentheses, several tables, several ORDER BY columns, prefix LIKE such as `'a*'`, anything but SELECT. Queries naming a table or column that was not imported are not turned into views.
- Measured: `cargo test` passes (13 library + 24 api tests). `to_view` is tested on one convertible form and six unsupported ones.
- **Unverified**: an end-to-end run on a real Access file (none available), and whether the SQL that jetdb's `query_to_sql` actually emits (brackets, quoting) matches the shapes assumed here. A mismatch falls on the "not imported" side.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、本物の Access ファイルでの `Access/Import` の実測(ファイルの用意が要る)、aruaru-db・MongoDB の Backend(実サーバー・クレート追加の確認が要る)、書き出したサイトでの検索とページ分けの実行確認、Access のフォーム・レポートの取り込み。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: measure `Access/Import` on a real Access file (needs a file), aruaru-db / MongoDB backends (need a real server or a crate), run search and paging in an exported site, import Access forms and reports. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.

## 2026-12-07 書き出したサイトの検索・ページ分けの確認 / Search and paging checked in the exported form

**日本語**
- 確認: 書き出したサイトの `db.js`(`DB_SCRIPT`、`bindDatabase` を文字列にしたもの)を、ビルダーとは別に評価し、45 行の表で試験した。20 行表示・「1 / 3(45)」、次へで `item21`、「item4」で絞ると 7 行で送り欄が隠れる。ビルダー内で関数を直接呼んだときと同じ結果。
- 制限: これは `db.js` の文字列を実ブラウザの同じページで評価した確認。書き出したフォルダーを別のサーバーで配信して開いた通しではない。書き出したサーバー(Rust・Go・FastAPI)からの一覧の取得とあわせた確認は未実施。

**English**
- Checked: the exported site's `db.js` (`DB_SCRIPT`, `bindDatabase` as a string) was evaluated on its own and run on a 45-row table: 20 rows shown with "1 / 3(45)", Next shows `item21`, and searching "item4" gives 7 rows with the pager hidden. Same result as calling the function directly in the builder.
- Limit: this evaluated the `db.js` string in a real browser page; it is not a full run of an exported folder served by another server. Combining it with list loading from the exported Rust, Go and FastAPI servers was not done.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、本物の Access ファイルでの実測(ファイルの用意が要る)、aruaru-db・MongoDB の Backend(実サーバー・クレート追加の確認が要る)、書き出したフォルダーをサーバーで配信した通し、Access のフォーム・レポートの取り込み。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: a real Access file measurement (needs a file), aruaru-db / MongoDB backends (need a real server or a crate), a full run of an exported folder served by a server, Access forms and reports import. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.

## 現在の状態(2026-12-07 12:57) / Current status

**日本語**
- 名前: RKintone と RACCESS は同じリポジトリ(2 つの実行ファイル `rkintone`・`raccess`、名前だけが違う)。API は Connect のみ(`POST /rkintone.<Service>/<Method>`)で、REST は作らない。
- できていること(実測済み): 表(Excel 風、罫線 ON/OFF と罫線のそろえ)/ アプリ・レコード・一覧・プロセス管理 / WEB サイトビルダー(登録フォーム・一覧、編集・削除・検索・20 件ずつのページ分け、Rust・Go・FastAPI の書き出しと窓口)/ データベース名の自動作成と変更・バックアップ・中身の削除 / Access の取り込み(表、単純なクエリは保存済み一覧、VBA)/ 保存先の差し替えの土台(`Backend` trait、`RKINTONE_STORAGE`)。`cargo test` は全件成功(ライブラリ 13・api 24)。
- 未確認・未実装: 本物の Access ファイルでの取り込み(ファイルが無い)、MongoDB・aruaru-db の保存先、PHP の窓口、認証、書き出したサイトを別のサーバーで配信した通し、Access のフォーム・レポート・マクロの取り込み、Access への書き出し。最新 commit の CI は実行中で結果は未確認。

**English**
- Names: RKintone and RACCESS are the same repository (two binaries, `rkintone` and `raccess`; only the name differs). The API is Connect only (`POST /rkintone.<Service>/<Method>`); no REST.
- Working (measured): Excel-like sheets (grid on/off, border alignment); apps, records, views, process management; the website builder (entry forms and boards with edit, delete, search and 20-row paging; Rust, Go and FastAPI exports with a gate); automatic database name, rename, backup and clearing; Access import (tables, simple queries as saved views, VBA); the base for switchable storage (`Backend` trait, `RKINTONE_STORAGE`). `cargo test` passes (13 library + 24 api).
- Unverified / not built: import from a real Access file (none available), MongoDB and aruaru-db backends, the PHP gate, authentication, a full run of an exported site served by another server, import of Access forms, reports and macros, export to Access. CI of the latest commit was still running.

## 2026-12-07 現状と完成予定(ループ停止時点) / Status and planned work at the loop stop

**日本語(現状・実測済み)**
- RKintone = RACCESS(同じリポジトリ、実行ファイル `rkintone`・`raccess`)。API は Connect のみ。
- 表(Excel 風・罫線 ON/OFF とそろえ)、アプリ・レコード・一覧・プロセス管理、WEB サイトビルダー(登録・編集・削除・検索・20 件ずつのページ分け。Rust・Go・FastAPI の書き出しと窓口)、データベース名の自動作成・変更・バックアップ・削除、Access 取り込み(表・単純なクエリ→保存済み一覧・VBA)、保存先の土台(`Backend` trait・`RKINTONE_STORAGE`)。`cargo test` 全件成功(13 + 24)。pl2pl は RKintone / Kintone と相互変換(`sql2kintone`・`rkintone2kintone` ほか)。
- 直近の CI: `18acfea` までの commit は成功。今回の docs commit の結果は未確認。VPS(`/root/repository/RKintone`)は最新へ fast-forward 済み(ソースのみ。ビルド・再起動はしていない)。

**完成予定(未了)**
1. 本物の Access ファイルでの `Access/Import` の実測(ファイルの用意が要る)。jetdb が出す SQL の形が `to_view` の想定と合うかも確認。
2. aruaru-db・MongoDB の `Backend`(実サーバー・クレート追加の確認が要る)。写真・動画の置き場所の切り替え。
3. 書き出したサイトを別のサーバーで配信した通し(Rust・Go・FastAPI の一覧取得と検索・ページ分けの組み合わせ)。版番号による衝突検出と認証。PHP の窓口(php-cli の導入許可が要る)。
4. Access のフォーム・レポート・マクロ・リレーションの取り込み、Access への書き出し。一覧の 500 件上限をなくす(サーバー側のページ分け)。
5. Rust+RPoRea / Poem+HTML5・CSS3・TypeScript・Bootstrap の画面構成の選択。

**English (status, measured)**
- RKintone = RACCESS (same repository; binaries `rkintone` and `raccess`). Connect-only API.
- Sheets (Excel-like, grid on/off and alignment), apps, records, views, process management, the website builder (add, edit, delete, search, 20-row paging; Rust, Go and FastAPI exports with a gate), automatic database name with rename, backup and clearing, Access import (tables, simple queries as saved views, VBA), the storage base (`Backend` trait, `RKINTONE_STORAGE`). `cargo test` all pass (13 + 24). pl2pl converts to and from RKintone / Kintone (`sql2kintone`, `rkintone2kintone` and more).
- CI: commits up to `18acfea` are green; the result of this docs commit is unchecked. The VPS clone (`/root/repository/RKintone`) is fast-forwarded (source only; nothing built or restarted).

**Planned (open)**
1. Measure `Access/Import` on a real Access file (needs a file); check that jetdb's SQL matches what `to_view` assumes.
2. aruaru-db and MongoDB backends (need a real server or a crate); switching where photos and videos live.
3. A full run of an exported site served by another server (list loading with search and paging against the Rust, Go and FastAPI servers); revision-conflict detection and authentication; the PHP gate (needs permission to install php-cli).
4. Import of Access forms, reports, macros and relationships, and export to Access; lifting the 500-record list cap (server-side paging).
5. Choosing the front end: Rust + RPoRea or Poem + HTML5, CSS3, TypeScript, Bootstrap.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾と RKintone の README の「現状と完成予定」を読んでください。RACCESS は RKintone の別名です。上の「完成予定」を 1 から順に、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md` and RKintone's README "Status and planned work". RACCESS is another name of RKintone. Work through the planned items from 1, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.

## 2026-12-10 VBA・Kintone JS の変換と、スクリプトの実行 / Converting VBA and Kintone JS, and running scripts

**日本語**
- 判断(設計を読んだ結果): RKintone・RACCESS は **VBA を実行しない**。Access の取り込み(`Access/Import`)は VBA のソースを返すだけで、Kintone 本体にも VBA は無い。そこで VBA 風の記述は「実行」ではなく「変換」の対象にした。Kintone 側は JavaScript カスタマイズ(`kintone.events.on`)を対象にした。
- 追加(1) 変換: `src/script_conv.rs`、Connect `rkintone.Scripts/Convert`(`{"from":"vba"|"kintone-js","to":"rust"|"python"|"mojo","source":"…","record":{…}}`、読み取りトークンでも可)と `rkintone convert-script <from> <to> <file> [record.json]`。対象: 変数(Dim/Const/var/let/const)・If/ElseIf/Else・For/Next・for(i=a;i<=b;i++)・Do While/While・Sub/Function/function・MsgBox/Debug.Print/console.log/alert・レコードの読み書き(VBA は `rs!項目`・`rs("項目")`・`Me!項目`、JS は `record.項目.value`・`record['項目'].value`・`event.record…`)・Len/UCase/LCase/Trim/CStr/Val/Int/Fix/Abs/Sqr と Math.floor 等。値は数・文字・真偽の動的な型で、変換先にも同じ小さな実行時を入れる(Kintone の値が文字で届くため。`+` は片方が文字なら連結)。対象外の書き方は推測せず「line N: …」の誤りにする。
- 追加(2) 実行: `src/script_run.rs`、Connect `rkintone.Scripts/Run`(`{"lang":"python"|"rust"|"mojo"|"rmojo","code":"…","record":{…},"timeout_ms":3000,"memory_mb":256}`)。**既定で無効**(サーバーで `RKINTONE_SCRIPTS=1`)。レコードは標準入力に JSON で渡る(Python は変数 `record` にも入る)。時間は最大30秒、メモリは最大1024MB、出力は64KiBまで。ファイル・ネットワークは既定で禁止で、許すには要求の `allow_files`/`allow_network` に加えてサーバーの `RKINTONE_SCRIPTS_ALLOW=files,network` が要る。
  - Python: `-I -S` と監査フック(open の書き込み・標準ライブラリ外の読み込み、socket、subprocess、ctypes などを拒否)+ Windows ジョブオブジェクト(メモリ・子プロセス1つ・CPU 時間)。
  - Rust: ファイル・ネットワーク・プロセス・環境・FFI・unsafe に触れる名前を含むソースを断ってから `rustc -F unsafe_code` でコンパイルし、ジョブオブジェクトで実行。
  - Mojo: WSL の `mojo run` を `ulimit -d`・`timeout -s KILL`・`unshare -rn`(ネットワークなし)で実行し、`open`・`Python`・`external_call` などの名前を断る。RMojo: `rmojo run`(`RKINTONE_RMOJO` で場所を指定)をジョブオブジェクトで実行し、同じ名前を断る。Linux では `ulimit` で制限する。
- 実測: `tests/scripts/` の見本(受注の合計)で、Kintone JS を node で動かした元の結果と、VBA・Kintone JS それぞれから変換した Python・Rust・Mojo(WSL, Mojo 1.3)の結果 **6 通りすべてが一致**(`bash tests/scripts/verify.sh`)。実行の制限: Python・Rust の 600MB 確保が 256MB の上限で失敗、無限ループが時間切れ、Python のファイル・socket・subprocess の拒否、Rust の `std::fs` の拒否、Mojo の時間切れ・メモリ不足・`open` の拒否、WSL の `unshare -rn` で外部へ接続できないこと、RMojo の実行を確認。`cargo test` の結果は下の「試験」を参照。
- 未確認・制限(正直に): **VBA の元のコードを本物の Access では動かしていない**(期待値は同じ処理の JS の実行結果と VBA の意味から作った)。VBA の ByRef・配列・オブジェクト(Set)・On Error・With、JS の配列・オブジェクト・非同期(Promise)・kintone.api・画面操作(kintone.app.record.setFieldShown など)は未対応。数の表示は整数と短い小数のみ確認(VBA の `Debug.Print 数` の先頭の空白は再現しない)。サンドボックスは完全な隔離ではない(Python の監査フックは抜け道が知られている、Rust・Mojo の禁止は名前の検査)。公開サーバーで有効にしないこと。Windows の Mojo は WSL 側の制限だけで、ジョブオブジェクトは使わない。画面(ボタン)は未実装で、API と CLI のみ。

**English**
- Decision (from reading the design): RKintone and RACCESS **do not execute VBA**. Access import only returns VBA source, and Kintone itself has no VBA. So VBA-like code is a conversion target, not something run. On the Kintone side the target is JavaScript customization (`kintone.events.on`).
- Added (1) conversion: `src/script_conv.rs`, Connect `rkintone.Scripts/Convert` (allowed with the read token) and `rkintone convert-script <from> <to> <file> [record.json]`. Covers variables, If/ElseIf/Else, For/Next and `for (i=a;i<=b;i++)`, Do While/While, Sub/Function/function, MsgBox/Debug.Print/console.log/alert, record reads and writes (`rs!code`, `rs("code")`, `Me!code`; `record.code.value`, `record['code'].value`, `event.record…`) and a few built-ins. Values are dynamic (number, string, boolean) and the same small runtime is emitted in each target (Kintone values arrive as strings; `+` concatenates if either side is a string). Anything else is a "line N: …" error, never a guess.
- Added (2) running: `src/script_run.rs`, Connect `rkintone.Scripts/Run`. **Off by default** (`RKINTONE_SCRIPTS=1` on the server). The record arrives as JSON on stdin (and as `record` in Python). Up to 30 s, 1024 MB and 64 KiB of output. Files and network are denied by default; allowing them needs both the request flags and the server's `RKINTONE_SCRIPTS_ALLOW=files,network`. Python: `-I -S`, an audit hook and a Windows job object (memory, one process, CPU time). Rust: a name check (no fs, net, process, env, FFI, unsafe), `rustc -F unsafe_code`, job object. Mojo: WSL `mojo run` under `ulimit -d`, `timeout -s KILL` and `unshare -rn`, plus a name check. RMojo: `rmojo run` (path in `RKINTONE_RMOJO`) in a job object with the same check. Linux uses `ulimit`.
- Measured: with the sample in `tests/scripts/` (an order total), the original Kintone JS run under node and the Python, Rust and Mojo (WSL, Mojo 1.3) programs converted from both VBA and Kintone JS **all six match** (`bash tests/scripts/verify.sh`). Limits: 600 MB allocations fail under a 256 MB cap in Python and Rust, infinite loops time out, Python file/socket/subprocess are refused, Rust `std::fs` is refused, Mojo time-out, out-of-memory and `open` refusal, no outbound connection under `unshare -rn`, and RMojo runs.
- Unverified / limits (honest): **the VBA original was not run in real Access** (the expectation comes from the equivalent JS run and VBA semantics). ByRef, arrays, objects (Set), On Error and With in VBA, and arrays, objects, async, `kintone.api` and UI calls in JS are not supported. Number printing was checked for integers and short decimals only (VBA's leading space in `Debug.Print number` is not reproduced). The sandbox is not full isolation (Python audit hooks have known bypasses; the Rust and Mojo denials are name checks): do not enable it on a public server. On Windows, Mojo is limited only inside WSL (no job object). No UI yet: API and CLI only.
- 試験 / Tests: `cargo test` 全件成功(ライブラリ 13・API 25・scripts_conv 3)/ all pass (13 library, 25 API, 3 scripts_conv). `verify.sh` 6/6 OK.

## 2026-12-10 VBA の With(レコード) / VBA With on the record

**日本語**
- 変換で `With rs` / `With Me` … `End With` を受け付けるようにした。中の `.項目` と `!項目` はレコードの項目、`.Edit`・`.Update`・`.AddNew` は捨てる。入れ子の With とレコード以外の With は未対応(誤りにする)。
- 実測: `cargo test` 全件成功(ライブラリ 13・API 25・scripts_conv 4、With の試験を追加)。`verify.sh` 6/6 一致。VPS(conoha:/root/repository/RKintone)へ反映(ソースのみ)。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-10 20:00。次は VBA の配列・On Error、JS の配列、画面のボタン。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- Conversion now accepts `With rs` / `With Me` … `End With`: `.code` and `!code` inside are record fields; `.Edit`, `.Update` and `.AddNew` are dropped. Nested With and With on anything else are errors.
- Measured: all `cargo test` pass (13 library, 25 API, 4 scripts_conv including a new With test); `verify.sh` 6/6 match. Deployed to the VPS (source only).
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-10 20:00. Next: VBA arrays and On Error, JS arrays, a UI button. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-10 画面に「スクリプトの変換」 / "Script conversion" on the top page

**日本語**
- トップ画面の「インポートとエクスポート」の下に「スクリプトの変換」を追加した。元(ACCESS VBA / Kintone JavaScript)と先(Python / Rust / Mojo)を選び、貼り付けたコードを `rkintone.Scripts/Convert` で変換して文字として表示する(画面からは実行しない)。
- 実測: 実ブラウザで VBA の `Sub A` を Python に変換し、`def u_a(rec):` を含む結果が出ること、コンソールに誤りが無いことを確認。`cargo test` 全件成功(13・25・4)。VPS へ反映(ソースのみ)。
- 未確認: 実際のマウス・キーボードでの操作。画面からの `Scripts/Run` は無い。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-10 20:00。次は VBA の配列・On Error、JS の配列。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- Added "Script conversion" under Import and export on the top page: choose the source (ACCESS VBA / Kintone JavaScript) and target (Python / Rust / Mojo), paste code, and the result of `rkintone.Scripts/Convert` is shown as text (never run from the page).
- Measured: in a real browser a VBA `Sub A` converted to Python containing `def u_a(rec):`, with no console errors. All `cargo test` pass (13, 25, 4). Deployed to the VPS (source only).
- Unverified: a real mouse and keyboard. There is no `Scripts/Run` button.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-10 20:00. Next: VBA arrays and On Error, JS arrays. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-10 VBA と Kintone JS の配列 / Arrays in VBA and Kintone JS

**日本語**
- 変換で配列を受け付けるようにした。VBA: `Dim a(n)`・`Dim a(下 To 上) [As String]`(境界は定数、0〜100000)、`ReDim`、`a(i)` の読み書き、`UBound`・`LBound`。JS: `const a = [...]`、`a[i]` の読み書き、`a.push(x)`、`a.length`。変換先は Rust `Vec<V>`、Python の list、Mojo `List[V]`。範囲外の添字は黙って広げず、どの言語でも誤りで止まる。
- 未対応(誤りにする): `ReDim Preserve`、配列の丸ごとの代入・受け渡し、多次元、JS の範囲外の読み(JS では undefined)。
- 実測: `verify.sh` を配列の見本(`arr.bas`・`arr.js`)に広げ、node で動かした元の JS と、VBA・JS から変換した Python・Rust・Mojo の **12 通りすべてが一致**。`cargo test` 全件成功(13・25・scripts_conv 5、配列の試験を追加)。VBA の元のコードを本物の Access では動かしていない。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。次は VBA の On Error。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- Conversion now accepts arrays. VBA: `Dim a(n)`, `Dim a(lo To hi) [As String]` (constant bounds, 0 to 100000), `ReDim`, reading and writing `a(i)`, `UBound`, `LBound`. JS: `const a = [...]`, reading and writing `a[i]`, `a.push(x)`, `a.length`. Targets use Rust `Vec<V>`, Python lists and Mojo `List[V]`. An out-of-range index stops with an error in every target rather than growing the array.
- Not supported (errors): `ReDim Preserve`, assigning or passing whole arrays, multiple dimensions, JS out-of-range reads (undefined in JS).
- Measured: `verify.sh` now also runs the array sample (`arr.bas`, `arr.js`); the original JS under node and Python, Rust and Mojo converted from VBA and JS **match in all 12 cases**. All `cargo test` pass (13, 25, scripts_conv 5 with a new array test). The VBA original was not run in real Access.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Next: VBA On Error. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-10 VBA の On Error GoTo / VBA On Error GoTo

**日本語**
- 変換で `On Error GoTo ラベル` … `ラベル:` を受け付けるようにした(手続きの一番外側に1組)。ラベルまでを保護し、誤りが起きるとラベル以降を実行する。誤りなしでラベルに着けば、VBA と同じくラベル以降もそのまま実行する。`Err.Number`・`Err.Description`・`Err.Raise 番号, , 説明`・`Err.Clear` に対応。配列の範囲外は 9「Subscript out of range」。呼び出した関数の中の誤りも呼び出し元の処理へ届く。変換先は Python・Mojo が try/except、Rust が `catch_unwind`(保護の中では panic の表示を止め、外では `error: 番号|説明` を出す)。
- 未対応(誤りにする): `On Error Resume Next`、`On Error GoTo 0`、`Resume`・`Resume Next`、入れ子や If・ループの中の `On Error`、1手続きに2つ以上。0 での割り算は誤りにならない(これまでどおり無限大・NaN。VBA は誤り 11)。
- 実測: `verify.sh` に `onerror.bas`(関数の中の `Err.Raise` と、配列の範囲外の捕捉)を加え、Python・Rust・Mojo の結果が VBA の意味から作った期待値と一致した(全体で **15/15**)。`cargo test` 全件成功(13・25・scripts_conv 6、On Error の試験を追加)。保護の外の誤りで、Rust が `error: 9|Subscript out of range` を出して終了コード 101 になることを確認した。本物の Access では動かしていない。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。次は `On Error Resume Next`、`Exit For`/`Exit Do`(今は手続きを抜ける扱い)、JS の try/catch。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- Conversion now accepts `On Error GoTo label` … `label:` (one pair at the top level of a procedure). Code up to the label is protected; on an error the code from the label on runs. Reaching the label without an error also falls through into it, as in VBA. `Err.Number`, `Err.Description`, `Err.Raise number, , description` and `Err.Clear` are supported. An array index out of range is error 9 "Subscript out of range". Errors inside called functions reach the caller's handler. Python and Mojo use try/except; Rust uses `catch_unwind` (panic output is silenced while protected, and outside it prints `error: number|description`).
- Not supported (errors): `On Error Resume Next`, `On Error GoTo 0`, `Resume` / `Resume Next`, `On Error` nested or inside If or loops, more than one per procedure. Division by zero does not raise (still infinity or NaN; VBA raises error 11).
- Measured: `verify.sh` gained `onerror.bas` (an `Err.Raise` in a function and a caught out-of-range index); Python, Rust and Mojo match the expectation derived from VBA semantics (**15/15** overall). All `cargo test` pass (13, 25, scripts_conv 6 with a new On Error test). An unprotected error makes Rust print `error: 9|Subscript out of range` and exit 101. Not run in real Access.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Next: `On Error Resume Next`, `Exit For` / `Exit Do` (currently treated as leaving the procedure), JS try/catch. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-10 Exit For・Exit Do・break と、見つけた不具合の修正 / Exit For, Exit Do, break, and bugs found

**日本語**
- 修正: VBA の `Exit For`・`Exit Do` が手続きごと抜けていた(前からの不具合)。ループだけを抜けるようにした。JS の `break` も受け付ける。ループの外の `Exit For`・`break` は誤りにする。
- 不具合の修正(実測で見つけた): `Dim s As String` が 0 で始まり、`s & 1` が `"01"` になっていた。VBA と同じく空の文字で始める。Mojo で真偽の値が `vb(true)`(Mojo では `True`)となり、`Do While True` が動かなかった。JS の `for (i = 1; …)`(let・var なし)を受け付ける。
- 調査(出典と採否): Microsoft Learn「Err object」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/err-object)と「On Error statement」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/on-error-statement)。採用: Err は手続きの終わりで消えることと、`On Error Resume Next` は呼んだ先の手続きでは効かないこと(次の Resume Next の設計に使う)。採用せず: `Exit For`・`Exit Do` が Err を消すかどうかは書かれていないので、消さない形のまま。GitHub で `vba transpiler python` を検索したが、該当するリポジトリは無かった(外部のコードは使っていない)。
- 実測: `verify.sh` に `loop.bas`・`loop.js` を加え、全体で **21/21 一致**(node の元の JS と、VBA・JS から変換した Python・Rust・Mojo)。`cargo test` 全件成功(13・25・scripts_conv 7)。
- 制限: ループの中の `Dim x As String` は回るたびに空に戻る(VBA では戻らない)。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 13:00。次は `On Error Resume Next`、JS の try/catch、`Select Case`。区切りごとに Web・GitHub で調べ、出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- Fixed: VBA `Exit For` and `Exit Do` used to leave the whole procedure (an older bug); they now leave only the loop. JS `break` is accepted. `Exit For` or `break` outside a loop is an error.
- Bugs found while measuring and fixed: `Dim s As String` started as 0, so `s & 1` gave `"01"`; it now starts as "" as in VBA. Mojo booleans were emitted as `vb(true)` (Mojo needs `True`), so `Do While True` failed. JS `for (i = 1; …)` without let or var is accepted.
- Research (sources and decisions): Microsoft Learn "Err object" (https://learn.microsoft.com/office/vba/language/reference/user-interface-help/err-object) and "On Error statement" (https://learn.microsoft.com/office/vba/language/reference/user-interface-help/on-error-statement). Adopted: Err is cleared at the end of a procedure, and `On Error Resume Next` does not apply inside called procedures (for the coming Resume Next design). Not adopted: the pages do not say whether `Exit For` or `Exit Do` clears Err, so Err is left unchanged. A GitHub search for `vba transpiler python` found no matching repository (no outside code used).
- Measured: `verify.sh` gained `loop.bas` and `loop.js`; **21/21 match** overall (the original JS under node and Python, Rust and Mojo converted from VBA and JS). All `cargo test` pass (13, 25, scripts_conv 7).
- Limit: `Dim x As String` inside a loop is reset to "" on every pass (VBA does not reset it).
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 13:00. Next: `On Error Resume Next`, JS try/catch, `Select Case`. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-11 Select Case・JS の try/catch・On Error Resume Next / Select Case, JS try/catch, On Error Resume Next

**日本語**
- VBA の `Select Case`: `Case 値, 値`・`Case 下 To 上`・`Case Is >= 値`(`Is` は省略可)・`Case Else`。式は最初に1回だけ計算し、最初に合った Case だけを実行する。
- JS の `try { } catch (e) { }` と `throw new Error('説明')`。catch の中では `e.message` が使える。`finally`、`e.message` 以外(`e.stack` など)、try の中から外のループを抜ける `break` は誤りにする。
- VBA の `On Error Resume Next`: それ以降の文を1つずつ保護し、誤りの文を飛ばして次へ進む。`Err.Number`・`Err.Description` は次の誤りか `Err.Clear` まで残る。If・For・While の中の文も1つずつ保護する。1手続きに On Error は1つまで。
- 調査(出典と採否): Microsoft Learn「Select Case statement」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/select-case-statement)と「Using Select Case statements」(https://learn.microsoft.com/office/vba/language/concepts/getting-started/using-select-case-statements)。採用: 式は1回だけ計算する、最初に合った Case だけを実行する、`Is` は省略できる。採用せず: To の小さい値を先に書くという決まりの検査(逆の場合は合わないだけ)。GitHub: `replicraft/vba-rs`(Rust の VBA の解析と実行環境、Apache-2.0、2026-11 更新)と `decalage2/ViperMonkey` を確認した。採用せず: 新しいパッケージを入れるには所有者の許可が要り、外部のコードは写さない方針のため。互換性の比較対象としてだけ記録する。
- 実測: `verify.sh` に `flow.bas`・`flow.js` を加え、全体で **27/27 一致**。`cargo test` 全件成功(13・25・scripts_conv 8)。
- 制限: Resume Next でも、If・ループの条件そのものの誤りは保護しない(VBA では条件の誤りのあと本体に入る)。JS の配列の範囲外は、JS と違い誤りになる。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 13:00。次は JS の switch、VBA の文字列関数(Left・Right・Mid・InStr・Replace)、JS の対応する関数。区切りごとに Web・GitHub で調べ、出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- VBA `Select Case`: `Case a, b`, `Case lo To hi`, `Case Is >= x` (`Is` may be omitted), `Case Else`. The subject is evaluated once and only the first matching Case runs.
- JS `try { } catch (e) { }` and `throw new Error('text')`; `e.message` works in the catch. `finally`, anything other than `e.message` (such as `e.stack`), and a `break` from inside a try to an outer loop are errors.
- VBA `On Error Resume Next`: every following statement is protected; a failing statement is skipped and execution goes on. `Err.Number` and `Err.Description` stay set until the next error or `Err.Clear`. Statements inside If, For and While are protected one by one. One On Error per procedure.
- Research (sources and decisions): Microsoft Learn "Select Case statement" (https://learn.microsoft.com/office/vba/language/reference/user-interface-help/select-case-statement) and "Using Select Case statements" (https://learn.microsoft.com/office/vba/language/concepts/getting-started/using-select-case-statements). Adopted: the subject is evaluated once, only the first matching Case runs, `Is` may be omitted. Not adopted: checking that the smaller bound comes before To (a reversed range simply never matches). GitHub: looked at `replicraft/vba-rs` (Rust VBA parser and runtime, Apache-2.0, updated 2026-11) and `decalage2/ViperMonkey`. Not adopted: a new package needs the owner's permission and outside code is not copied; recorded only as a compatibility reference.
- Measured: `verify.sh` gained `flow.bas` and `flow.js`; **27/27 match** overall. All `cargo test` pass (13, 25, scripts_conv 8).
- Limits: with Resume Next, an error in an If or loop condition itself is not protected (VBA enters the body after a failing condition). JS out-of-range array access is an error, unlike JS.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 13:00. Next: JS switch, VBA string functions (Left, Right, Mid, InStr, Replace) and their JS counterparts. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-11 文字列関数と JS の switch / String functions and JS switch

**日本語**
- VBA: `Left`・`Right`・`Mid`(2・3引数)・`InStr`(2・3引数、見つからなければ 0)・`Replace`(3引数、すべて置き換え)。`$` 付きも可。負の長さや 1 未満の開始位置は、VBA と同じく誤り 5「Invalid procedure call or argument」(On Error で捕まえられる)。
- JS: `slice`(負の数は後ろから)・`substring`(負は 0、逆なら入れ替え)・`indexOf`・`includes`・`startsWith`・`charAt`・`replace`(文字で指定したとき最初の1つだけ)・`replaceAll`。変数のあとのメソッド(`s.slice(…)` など)とつなげた呼び出しも受け付ける。
- JS の `switch`: 一時変数と if の並びにする。`case` をいくつ重ねてもよく、`default` も使える。各 case は `break` か `return` で終える(落ちる形は誤り)。
- 文字は1文字ずつ数える(Rust は char、Python は str、Mojo は codepoint)。Python の出力は UTF-8 にした(Windows で日本語が文字化けしていた不具合を修正)。
- 調査(出典と採否): Microsoft Learn「Mid function」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/mid-function)・「InStr function」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/instr-function)・「Replace function」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/replace-function)。採用: Mid の長さの省略は最後まで、開始が長さを超えると空、InStr は見つからなければ 0、Replace は既定ですべて置き換え。採用せず(未対応): InStr・Replace の compare(大小文字を無視)、Replace の start・count。MDN「String.prototype.slice」(https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/slice)・「substring」(https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/substring)。採用: slice は負を後ろから数え、逆なら空。substring は負を 0 にし、逆なら入れ替える。端の動きは node で実測して試験にした。
- 実測: `verify.sh` に `str.bas`・`str.js`(日本語を含む)を加え、全体で **33/33 一致**。`cargo test` 全件成功(13・25・scripts_conv 9)。
- 制限: JS の長さは UTF-16 で数えるため、絵文字など BMP の外の文字では JS と結果が違う。switch の比較は `===` ではなく、文字と数を比べるとき数として比べる(`"9"` と `9` は同じとみなす)。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 19:00。次は VBA の日付関数(Date・DateAdd・Format)と JS の Date、`Exit Function` の中の On Error の確認。区切りごとに Web・GitHub で調べ、出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- VBA: `Left`, `Right`, `Mid` (2 or 3 arguments), `InStr` (2 or 3 arguments, 0 when not found), `Replace` (3 arguments, replaces all); `$` forms too. A negative length or a start below 1 raises error 5 "Invalid procedure call or argument" as in VBA (catchable with On Error).
- JS: `slice` (negatives count from the end), `substring` (negatives become 0, reversed bounds swap), `indexOf`, `includes`, `startsWith`, `charAt`, `replace` (first match only for a string pattern), `replaceAll`. Methods after variables (`s.slice(…)`) and chained calls are accepted.
- JS `switch`: lowered to a temp variable and an if chain. Several stacked `case` labels and `default` work. Each case must end with `break` or `return` (fall-through is an error).
- Characters are counted one by one (Rust char, Python str, Mojo codepoint). Python output is now UTF-8 (fixes garbled Japanese on Windows).
- Research (sources and decisions): Microsoft Learn "Mid function" (https://learn.microsoft.com/office/vba/language/reference/user-interface-help/mid-function), "InStr function" (https://learn.microsoft.com/office/vba/language/reference/user-interface-help/instr-function), "Replace function" (https://learn.microsoft.com/office/vba/language/reference/user-interface-help/replace-function). Adopted: Mid without a length runs to the end, a start past the end gives "", InStr returns 0 when not found, Replace replaces every match by default. Not adopted (unsupported): the compare argument (case-insensitive) of InStr and Replace, and Replace's start and count. MDN "String.prototype.slice" (https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/slice) and "substring" (https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/substring). Adopted: slice counts negatives from the end and returns "" when reversed; substring clamps negatives to 0 and swaps reversed bounds. The edge cases were measured with node and turned into a test.
- Measured: `verify.sh` gained `str.bas` and `str.js` (with Japanese text); **33/33 match** overall. All `cargo test` pass (13, 25, scripts_conv 9).
- Limits: JS counts length in UTF-16, so characters outside the BMP (such as emoji) give different results from JS. switch compares loosely rather than with `===` (`"9"` and `9` count as equal).
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 19:00. Next: VBA date functions (Date, DateAdd, Format) and JS Date. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-11 日付関数(VBA の Date・DateAdd・Format、JS の Date) / Date functions

**日本語**
- VBA: `Date`(括弧なし・あり)・`DateSerial`・`DateAdd`(単位 `d` `y` `w` `ww` `m` `q` `yyyy`)・`DateDiff`(`d` `y` `m` `q` `yyyy`)・`DateValue`・`CDate`・`Year`・`Month`・`Day`・`Weekday`(日曜=1)・`Format(日付, "yyyy/mm/dd")`(`yyyy` `yy` `mm` `m` `dd` `d` とそのほかの文字)。
- JS: `new Date()`・`new Date('2026-12-11')`・`new Date(年, 月0始まり, 日)` と `getFullYear`・`getMonth`・`getDate`・`getDay`。
- 日付は `YYYY-MM-DD` の文字で持つ(Kintone の日付の項目と同じ形)。`DateSerial` と `new Date(年,月,日)` は範囲外の月・日を繰り上げる(2/31 → 3/3、日 0 → 前月末)。`DateAdd` の月・年は月末にそろえる(1/31 + 1か月 → 2/28)。存在しない日付の文字は誤り 13、知らない単位は誤り 5(On Error で捕まえられる)。
- 今日の日付は日本時間(UTC+9)で、環境変数 `RK_TODAY` があればその日付。今日の日付を使わないプログラムからは、時計と環境変数に触れる部分を出力しない。使うプログラムはサンドボックス(`Scripts/Run`)では Rust と Mojo が断られる(時計・環境変数を読むため)。
- 調査(出典と採否): Microsoft Learn「DateAdd function」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/dateadd-function)と「DateSerial function」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/dateserial-function)。採用: DateAdd は無効な日付を返さない(月末にそろえる)、DateSerial は範囲外を繰り上げる。MDN「Date() constructor」(https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Date/Date)。採用: 月は 0 始まりで、範囲外は繰り上がる。採用せず: 日付だけの文字列を UTC として読む点(日付として扱う。UTC より西の地域では JS と1日ずれる)。日数の計算は公開されている暦の計算法(紀元からの日数)を自分で書いた(外部のコードとパッケージは使っていない)。
- 実測: `verify.sh` に `date.bas`・`date.js`・`datevba.bas` を加え、全体で **42/42 一致**(node の元の JS と、Python・Rust・Mojo)。`cargo test` 全件成功(13・25・scripts_conv 10、日付の試験を追加)。
- 制限: VBA の日付は `2026-12-11` の形で表示する(日本の Access の `2026/12/11` とは違う。`Format` で直せる)。時刻(`Now`・`Hour` など)、`Format` の数・曜日名・月名、JS の `setDate` など変更の関数、日付どうしの引き算、`toISOString` は未対応(誤りにする)。JS で Date を直接表示すると node と文字が違う。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 19:00。次は VBA の時刻(Now・Hour・Minute)と数の Format、JS の日付の変更(setDate など)。区切りごとに Web・GitHub で調べ、出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- VBA: `Date` (with or without parentheses), `DateSerial`, `DateAdd` (units `d` `y` `w` `ww` `m` `q` `yyyy`), `DateDiff` (`d` `y` `m` `q` `yyyy`), `DateValue`, `CDate`, `Year`, `Month`, `Day`, `Weekday` (Sunday = 1) and `Format(date, "yyyy/mm/dd")` (`yyyy` `yy` `mm` `m` `dd` `d`, other characters literal).
- JS: `new Date()`, `new Date('2026-12-11')`, `new Date(year, month0, day)` with `getFullYear`, `getMonth`, `getDate`, `getDay`.
- Dates are `YYYY-MM-DD` strings (the Kintone date field format). `DateSerial` and `new Date(y, m, d)` roll over out-of-range months and days (Feb 31 → Mar 3, day 0 → last day of the previous month). `DateAdd` by months or years clamps to the month end (Jan 31 + 1 month → Feb 28). A non-existent date string is error 13 and an unknown unit error 5 (catchable with On Error).
- Today is Japan time (UTC+9), or the `RK_TODAY` environment variable when set. Programs that never use today get no clock or environment code; programs that do are refused by the Rust and Mojo sandbox checks (`Scripts/Run`).
- Research (sources and decisions): Microsoft Learn "DateAdd function" and "DateSerial function" (URLs above). Adopted: DateAdd never returns an invalid date (clamps to month end), DateSerial rolls over. MDN "Date() constructor" (URL above). Adopted: zero-based months that roll over. Not adopted: date-only strings parsed as UTC (treated as calendar dates; west of UTC JS differs by one day). The day-count arithmetic is the public civil-calendar algorithm written here (no outside code or packages).
- Measured: `verify.sh` gained `date.bas`, `date.js` and `datevba.bas`; **42/42 match** overall (the original JS under node, and Python, Rust and Mojo). All `cargo test` pass (13, 25, scripts_conv 10 with a new date test).
- Limits: VBA dates print as `2026-12-11` (Japanese Access shows `2026/12/11`; use `Format`). Times (`Now`, `Hour` ...), number, weekday-name and month-name `Format`, JS setters such as `setDate`, date subtraction and `toISOString` are not supported (errors). Printing a JS Date directly differs from node.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 19:00. Next: VBA time (Now, Hour, Minute) and number Format, JS date setters. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-11 時刻・数の Format・JS の日付を変える関数 / Time, number Format and JS date setters

**日本語**
- VBA: `Now`(`YYYY-MM-DD HH:MM:SS`)・`Hour`・`Minute`・`Second`。`Format` の日付に `hh` `h` `nn` `n` `ss` `s` を追加。`Format` の書式の文字に `#` か `0` があれば数の書式: `#,##0`・`0.00`・`000`・`0.0%`・`¥#,##0`・`#,##0円`・`#.##`(前後の文字はそのまま。四捨五入は 0 から遠い側)。`;` で分ける書式は誤りにする。
- JS: `d.setDate(x)`・`setMonth(x)`・`setFullYear(x)`(範囲外は繰り上がる。1/31 に setDate(32) → 2/1)、`getHours`・`getMinutes`・`getSeconds`。`new Date()` は今の日時、`new Date('…T09:05:30')` は時刻も持つ。
- 時計: `RK_NOW`(`YYYY-MM-DD HH:MM:SS`)で今の日時を固定できる。日本時間。
- 調査(出典と採否): Microsoft Learn「Format function」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/format-function-visual-basic-for-applications)。採用: `,` で3桁区切り、`%` は 100 倍、`0` は必ず出す桁、`#` は要るときだけの桁。採用せず: `;` で分ける2〜4つの書式と、`Standard` などの名前の書式(今回は対象外)。MDN の setDate・setMonth の説明(範囲外は繰り上がる)を採用。外部のコードとパッケージは使っていない。
- 実測: `verify.sh` に `timefmt.bas`・`setdate.js` を加え、全体で **48/48 一致**(node の元の JS を含む)。`cargo test` 全件成功(13・25・scripts_conv 10)。
- 制限: `DateAdd` など日付の関数と setter は時刻を落とす。`DateAdd` の `h` `n` `s`、`setHours` など時刻の setter、時刻だけの文字(`"10:30"`)、名前の書式、負の数の `-0.0`(VBA は `-0.0`、ここでは `0.0`)、浮動小数の丸めの細かい違い(2.675 など)は未対応か未確認。本物の Access では動かしていない。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 19:00。次は `DateAdd` の時・分・秒、名前の書式(Currency・Standard)、JS の `toFixed`・`toLocaleString`。区切りごとに Web・GitHub で調べ出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- VBA: `Now` (`YYYY-MM-DD HH:MM:SS`), `Hour`, `Minute`, `Second`. Date `Format` gains `hh` `h` `nn` `n` `ss` `s`. A `Format` pattern containing `#` or `0` is a number format: `#,##0`, `0.00`, `000`, `0.0%`, `¥#,##0`, `#,##0円`, `#.##` (surrounding text kept; halves round away from zero). Patterns with `;` sections are errors.
- JS: `d.setDate(x)`, `setMonth(x)`, `setFullYear(x)` (overflow rolls over: Jan 31 setDate(32) → Feb 1), `getHours`, `getMinutes`, `getSeconds`. `new Date()` is now, and `new Date('…T09:05:30')` keeps the time.
- Clock: `RK_NOW` (`YYYY-MM-DD HH:MM:SS`) fixes the current time; Japan time otherwise.
- Research (sources and decisions): Microsoft Learn "Format function" (URL above). Adopted: `,` groups thousands, `%` multiplies by 100, `0` always prints a digit, `#` only when needed. Not adopted this time: two-to-four `;` sections and named formats such as `Standard`. MDN setDate/setMonth (overflow rolls over) adopted. No outside code or packages.
- Measured: `verify.sh` gained `timefmt.bas` and `setdate.js`; **48/48 match** overall (including the original JS under node). All `cargo test` pass (13, 25, scripts_conv 10).
- Limits: date functions and setters drop the time. `DateAdd` with `h` `n` `s`, time setters such as `setHours`, time-only strings (`"10:30"`), named formats, negative zero (`-0.0` in VBA, `0.0` here) and fine floating-point rounding differences (e.g. 2.675) are unsupported or unverified. Not run in real Access.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 19:00. Next: `DateAdd` hours/minutes/seconds, named formats (Currency, Standard), JS `toFixed` and `toLocaleString`. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-11 DateAdd の時・分・秒、名前の書式、JS の toFixed・toLocaleString / DateAdd h/n/s, named formats, toFixed, toLocaleString

**日本語**
- VBA `DateAdd("h"|"n"|"s", 数, 日時)`: 時刻を持った `YYYY-MM-DD HH:MM:SS` を返す(日付をまたげば繰り上がる。23:30 に 45 分 → 翌年 1/1 00:15)。
- VBA の名前の書式(日本の設定に合わせた): `Currency` → `¥#,##0`、`Standard` → `#,##0.00`、`Fixed` → `0.00`、`Percent` → `0.00%`、`Short Date` → `yyyy/mm/dd`、`Long Time` → `h:nn:ss`、`Short Time` → `hh:nn`(大小文字は区別しない、書式が文字の定数のときだけ)。
- JS: `x.toFixed(n)`(0〜20、0.5 は 0 から遠い側。2 進の値のまま丸めるので `(1.005).toFixed(2)` は JS と同じ `1.00`)と、数の `toLocaleString()`(3桁区切り、小数は3桁まで、日本の設定)。
- 調査(出典と採否): MDN「Number.prototype.toFixed()」(https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Number/toFixed)と「Intl.NumberFormat() constructor」(https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/NumberFormat/NumberFormat)。採用: toFixed は 2 進の値をそのまま丸める(1.005 → 1.00)、toLocaleString の小数は最大3桁。採用せず: 地域の指定(`toLocaleString('en-US')` など)と Date の toLocaleString。VBA の名前の書式は Microsoft Learn「Format function」(前回と同じ)の一覧から、日本の Access の表示に合わせた。
- 実測: `verify.sh` に `named.bas`・`tofixed.js` を加え、全体で **54/54 一致**(node の元の JS を含む)。`cargo test` 全件成功(13・25・scripts_conv 10)。
- 制限: `Currency` は円(小数なし)に固定。`General Number`・`Medium Date` など他の名前の書式、`toLocaleString` の引数、Date の `toLocaleString`、`toFixed` の 1.45 のような 2 進の値の端の違いは未対応か未確認。本物の Access では動かしていない。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 19:00。次は VBA の `Round`・`Mod`・`\`(整数の割り算)と、JS の `Math.round`・`parseInt`・`parseFloat`。区切りごとに Web・GitHub で調べ出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- VBA `DateAdd("h"|"n"|"s", n, datetime)` returns `YYYY-MM-DD HH:MM:SS` and rolls over days (23:30 plus 45 minutes on Dec 31 gives Jan 1 00:15).
- VBA named formats (Japanese settings): `Currency` → `¥#,##0`, `Standard` → `#,##0.00`, `Fixed` → `0.00`, `Percent` → `0.00%`, `Short Date` → `yyyy/mm/dd`, `Long Time` → `h:nn:ss`, `Short Time` → `hh:nn` (case-insensitive, only when the format is a string constant).
- JS: `x.toFixed(n)` (0 to 20, halves away from zero, rounding the binary value so `(1.005).toFixed(2)` is `1.00` as in JS) and number `toLocaleString()` (thousands separators, up to 3 decimals, Japanese settings).
- Research (sources and decisions): MDN "Number.prototype.toFixed()" and "Intl.NumberFormat() constructor" (URLs above). Adopted: toFixed rounds the binary value (1.005 → 1.00); toLocaleString keeps at most 3 decimals. Not adopted: locale arguments (`toLocaleString('en-US')`) and Date toLocaleString. VBA named formats follow the Microsoft Learn "Format function" list, matched to Japanese Access output.
- Measured: `verify.sh` gained `named.bas` and `tofixed.js`; **54/54 match** overall (including the original JS under node). All `cargo test` pass (13, 25, scripts_conv 10).
- Limits: `Currency` is fixed to yen with no decimals. Other named formats (`General Number`, `Medium Date` ...), toLocaleString arguments, Date toLocaleString and binary edge cases of toFixed such as 1.45 are unsupported or unverified. Not run in real Access.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 19:00. Next: VBA `Round`, `Mod`, `\` (integer division) and JS `Math.round`, `parseInt`, `parseFloat`. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-11 Round(偶数丸め)・Mod・`\`、JS の Math.round・parseInt・parseFloat / Round, Mod, integer division, Math.round, parseInt, parseFloat

**日本語**
- VBA `Round(x[, 桁])`: ちょうど半分は偶数へ(2.5 → 2、3.5 → 4、-2.5 → -2、`Round(1.125, 2)` → 1.12)。
- VBA `Mod` と `\`: 先に両辺を偶数丸めで整数にしてから計算する(`5.5 Mod 2` → 0、`7.5 \ 2` → 4)。余りは割られる数と同じ符号(`-7 Mod 3` → -1)。0 で割ると誤り 11(On Error で捕まえられる)。JS の `%` はこれまでどおり小数の余り。
- JS `Math.round`: 半分は大きい方へ(2.5 → 3、-2.5 → -2)。`parseInt`: 先頭の空白を飛ばし、読める整数の部分だけを読む(`'12px'` → 12、`'  -7.9'` → -7、`'abc'` → NaN)。基数は 10 だけ受け付ける。`parseFloat`: 読める小数の部分だけを読む(`'3.14abc'` → 3.14、`'.5e1x'` → 5、`'-Infinity'`)。
- 修正: Python と Mojo で NaN・無限大が `nan`・`-inf` と出ていた。JS と同じく `NaN`・`Infinity`・`-Infinity` と出す(Rust も同じにした)。
- 調査(出典と採否): Microsoft Learn「Round function」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/round-function)。採用: 半分は偶数へ丸める(いわゆる銀行丸め)、桁を省くと整数。`Mod` と `\` が両辺を丸めることは今回の検索では Microsoft の説明で確かめられなかった(VBA の既知の動きとして採用し、未確認と記録する)。MDN の parseInt・parseFloat・Math.round の説明に従った。外部のコードとパッケージは使っていない。
- 実測: `verify.sh` に `round.bas`・`parse.js` を加え、全体で **60/60 一致**(node の元の JS を含む)。`cargo test` 全件成功(13・25・scripts_conv 10)。
- 制限: `Round` は 2 進の値で丸めるので、`Round(2.675, 2)` のような端は VBA と違うことがある。`parseInt` の `0x`・基数 10 以外、`Math.round` 以外の Math(max・min・pow・ceil)は未対応。本物の Access では動かしていない。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 19:00。次は JS の Math.max・min・pow・ceil と VBA の `^`・`Sgn`。区切りごとに Web・GitHub で調べ出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- VBA `Round(x[, digits])` rounds exact halves to even (2.5 → 2, 3.5 → 4, -2.5 → -2, `Round(1.125, 2)` → 1.12).
- VBA `Mod` and `\` round both operands to integers (half to even) first (`5.5 Mod 2` → 0, `7.5 \ 2` → 4); the remainder takes the dividend's sign (`-7 Mod 3` → -1); dividing by zero is error 11 (catchable). JS `%` stays a fractional remainder.
- JS `Math.round` rounds halves up (2.5 → 3, -2.5 → -2). `parseInt` skips leading spaces and reads the integer prefix (`'12px'` → 12, `'  -7.9'` → -7, `'abc'` → NaN); only radix 10 is accepted. `parseFloat` reads the decimal prefix (`'3.14abc'` → 3.14, `'.5e1x'` → 5, `'-Infinity'`).
- Fixed: Python and Mojo printed NaN and infinities as `nan` and `-inf`; all targets now print `NaN`, `Infinity`, `-Infinity` as JS does.
- Research (sources and decisions): Microsoft Learn "Round function" (URL above). Adopted: halves round to even (banker's rounding); no digits gives an integer. That `Mod` and `\` round their operands was not confirmed in Microsoft's pages in this search (adopted as known VBA behavior and recorded as unverified). MDN parseInt, parseFloat and Math.round followed. No outside code or packages.
- Measured: `verify.sh` gained `round.bas` and `parse.js`; **60/60 match** overall (including the original JS under node). All `cargo test` pass (13, 25, scripts_conv 10).
- Limits: `Round` works on the binary value, so edges like `Round(2.675, 2)` may differ from VBA. `parseInt` with `0x` or radixes other than 10, and Math other than round (max, min, pow, ceil) are unsupported. Not run in real Access.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 19:00. Next: JS Math.max, min, pow, ceil and VBA `^`, `Sgn`. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-11 JS の Math.max・min・pow・ceil と VBA の ^・Sgn / Math.max, min, pow, ceil and VBA ^, Sgn

**日本語**
- JS: `Math.max(…)`・`Math.min(…)`(引数はいくつでも。引数なしは -Infinity / Infinity、NaN が1つでもあれば NaN)、`Math.pow(a, b)`(負の数の小数乗は NaN)、`Math.ceil`。
- VBA: `a ^ b`(単項の `-` より先に計算し、左から結ぶ: `-2 ^ 2` → -4、`2 ^ 3 ^ 2` → 64、`2 ^ -1` → 0.5)と `Sgn`(1・0・-1)。
- 調査(出典と採否): Microsoft Learn「Operator precedence」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/operator-precedence)と「^ operator」(https://learn.microsoft.com/office/vba/language/reference/user-interface-help/carrot-operator)。採用: `^` は否定(`-`)より優先、複数の `^` は左から。LibreOffice の Basic では `-` が先になる不具合報告があるので、Access の VBA の順を採った。MDN の Math.max・min(引数なしと NaN)に従った。外部のコードとパッケージは使っていない。
- 実測: `verify.sh` に `mathx.js`・`power.bas` を加え、全体で **66/66 一致**(node の元の JS を含む)。`cargo test` 全件成功(13・25・scripts_conv 10)。
- 気づいた制限: VBA は Double を有効数字15桁で表示する(`1200 * 1.1 ^ 2` は `1452`)が、変換先は最短の正確な表記(`1452.0000000000005`)で出す。割り切れない小数の表示は VBA と違う。VBA の負の数の小数乗(誤り 5)は NaN になる。`**`(JS)は未対応。本物の Access では動かしていない。
- 再開メッセージ: 前の続きです。`aon-co-jp/RKintone` を clone し README 末尾を読む。期限 2026-12-11 19:00。次は VBA の Double の15桁表示、JS の `**` と `Math.sign`・`Math.min`/`max` 以外の残り。区切りごとに Web・GitHub で調べ出典と採否を PORTING に日英で記録。実測してから完了、秘密なし、新しい REST なし、毎回日英で4文書・commit・push・VPS 反映、返答は日本語のみ。

**English**
- JS: `Math.max(…)` and `Math.min(…)` (any number of arguments; none gives -Infinity / Infinity; any NaN gives NaN), `Math.pow(a, b)` (a negative base with a fractional exponent is NaN), `Math.ceil`.
- VBA: `a ^ b` (before unary `-`, left to right: `-2 ^ 2` → -4, `2 ^ 3 ^ 2` → 64, `2 ^ -1` → 0.5) and `Sgn` (1, 0, -1).
- Research (sources and decisions): Microsoft Learn "Operator precedence" and "^ operator" (URLs above). Adopted: `^` before negation, several `^` left to right. A LibreOffice Basic bug report shows `-` applied first there; Access VBA's order was chosen. MDN Math.max/min (no arguments, NaN) followed. No outside code or packages.
- Measured: `verify.sh` gained `mathx.js` and `power.bas`; **66/66 match** overall (including the original JS under node). All `cargo test` pass (13, 25, scripts_conv 10).
- Limits found: VBA prints a Double with 15 significant digits (`1200 * 1.1 ^ 2` shows `1452`), while the targets print the shortest exact form (`1452.0000000000005`), so non-terminating decimals print differently from VBA. VBA's error 5 for a negative base with a fractional exponent becomes NaN. JS `**` is not supported. Not run in real Access.
- Resume: clone `aon-co-jp/RKintone`, read the end of README. Deadline 2026-12-11 19:00. Next: VBA 15-digit Double printing, JS `**` and `Math.sign`. Research on the web and GitHub at each step and record sources and decisions in PORTING in JA/EN. Verify first, no secrets, no new REST, update the four docs in JA/EN, commit, push, VPS each time; reply in Japanese.

## 2026-12-16 / Work paused / 作業停止時点の記録

The local revision `8c87de2` passed 13 library tests. At the time of testing it was 15 commits behind `origin/main`. RACCESS and RKintone share this implementation.

ローカル版 `8c87de2` のライブラリテスト13件が合格しました。検証時点で `origin/main` より15コミット前の版です。RACCESS と RKintone はこの実装を共有します。

## 2026-12-16 / Verification on drive F / F ドライブでの再検証

All 48 tests passed at a068cdf after the fast-forward, including 13 library tests and 35 integration and conversion tests.

更新後の a068cdf でライブラリ13件、連携・変換35件の計48件が合格しました。

## Compatibility check

For a RACCESS round trip, compare the field order, codes, labels and required flags before and after conversion.

[PORTING.md](PORTING.md) · [POLICY.md](POLICY.md) · [AGENTS.md](AGENTS.md)
