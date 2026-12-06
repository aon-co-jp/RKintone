use rkintone::{router, store::Store, Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `rkintone hash-token`: 標準入力のトークンを、利用者の設定に書く SHA-256 にする
    if std::env::args().nth(1).as_deref() == Some("hash-token") {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        let token = line.trim_end_matches(['\r', '\n']);
        if token.len() < 16 {
            return Err("use a token of 16 characters or more".into());
        }
        println!("{}", rkintone::access::hash(token));
        return Ok(());
    }
    let data = std::env::var("RKINTONE_DATA").unwrap_or_else(|_| "rkintone.json".into());
    let port: u16 = match std::env::var("RKINTONE_PORT") {
        Ok(v) => v.parse()?,
        Err(_) => 8080,
    };
    let token = std::env::var("RKINTONE_TOKEN").ok().filter(|t| !t.is_empty());
    let read_token = std::env::var("RKINTONE_READ_TOKEN").ok().filter(|t| !t.is_empty());
    if read_token.is_some() && token.is_none() {
        return Err("RKINTONE_READ_TOKEN needs RKINTONE_TOKEN".into());
    }
    let users = match std::env::var("RKINTONE_USERS").ok().filter(|p| !p.is_empty()) {
        Some(path) => rkintone::access::users(&std::fs::read_to_string(&path)?).map_err(|e| e.message)?,
        None => Vec::new(),
    };
    let store = Store::open(data.into())?;
    // 初回だけ、自動見積もりのサンプルを登録する
    store.write(|d| d.seed()).map_err(|e| e.message)?;
    let app = router(Config { store, token, read_token, users });
    // 手元だけで待ち受ける。外へ出すときは、前に TLS を持つサーバーを置き、RKINTONE_TOKEN を設定する。
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("RKintone: http://127.0.0.1:{port}/");
    axum::serve(listener, app).await?;
    Ok(())
}
