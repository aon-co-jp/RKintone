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
