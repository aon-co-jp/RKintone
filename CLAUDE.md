# RKintone 開発方針 / Development policy

**日本語**
- Rust 製の自前運用できる業務アプリ用データベース(オープンソース)。サイボウズの kintone とは無関係。商標・画面・コードを流用しない。
- API は Connect のみ(版番号なし、足すだけで進化)。REST は作らない。
- 外からの JSON は RS-JSON の上限つきの読み込みを使う。待ち受けは 127.0.0.1。秘密は書かない。
- 実測してから「完了」と書く。README・CLAUDE・PORTING・POLICY を日英で更新する。

**English**
- A self-hosted, open-source business-app database in Rust. Unrelated to Cybozu's kintone; do not reuse its trademarks, screens or code.
- Connect only (versionless, additive evolution); no REST.
- Read outside JSON with RS-JSON's limited readers; bind to 127.0.0.1; never write secrets.
- Write "done" only after measuring; update README, CLAUDE, PORTING and POLICY in Japanese and English.
