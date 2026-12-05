use rkintone::{router, store::Store, Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    let store = Store::open(data.into())?;
    // 初回だけ、自動見積もりのサンプルを登録する
    store.write(|d| d.seed()).map_err(|e| e.message)?;
    let app = router(Config { store, token, read_token });
    // 手元だけで待ち受ける。外へ出すときは、前に TLS を持つサーバーを置き、RKINTONE_TOKEN を設定する。
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("RKintone: http://127.0.0.1:{port}/");
    axum::serve(listener, app).await?;
    Ok(())
}
