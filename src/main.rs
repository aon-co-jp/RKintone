use rkintone::{router, store::Store, Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = std::env::var("RKINTONE_DATA").unwrap_or_else(|_| "rkintone.json".into());
    let port: u16 = match std::env::var("RKINTONE_PORT") {
        Ok(v) => v.parse()?,
        Err(_) => 8080,
    };
    let token = std::env::var("RKINTONE_TOKEN").ok().filter(|t| !t.is_empty());
    let app = router(Config { store: Store::open(data.into())?, token });
    // 手元だけで待ち受ける。外へ出すときは、前に TLS を持つサーバーを置き、RKINTONE_TOKEN を設定する。
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("RKintone: http://127.0.0.1:{port}/");
    axum::serve(listener, app).await?;
    Ok(())
}
