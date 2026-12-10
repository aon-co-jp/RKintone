use rkintone::{router, store::Store, Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `raccess` の名前で起動すると、表示が RACCESS になる(中身は同じ)
    let raccess = std::env::current_exe().ok().and_then(|p| p.file_stem().map(|s| s.to_string_lossy().eq_ignore_ascii_case("raccess"))).unwrap_or(false);
    rkintone::set_brand(if raccess { "RACCESS" } else { "RKintone" });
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
    // `rkintone convert-script <vba|kintone-js> <rust|python|mojo> <file> [record.json]`: 変換結果を標準出力へ
    if std::env::args().nth(1).as_deref() == Some("convert-script") {
        let args: Vec<String> = std::env::args().skip(2).collect();
        let [from, to, file, rest @ ..] = args.as_slice() else {
            return Err("usage: rkintone convert-script <vba|kintone-js> <rust|python|mojo> <file> [record.json]".into());
        };
        let lang = rkintone::script_conv::Lang::parse(to).ok_or("to must be rust, python or mojo")?;
        let record = match rest.first() {
            Some(r) => serde_json::from_str(&std::fs::read_to_string(r)?)?,
            None => Default::default(),
        };
        print!("{}", rkintone::script_conv::convert(from, &std::fs::read_to_string(file)?, lang, None, &record)?);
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
    let store = Store::open_named(&std::env::var("RKINTONE_STORAGE").unwrap_or_default(), data.into())?;
    // 初回だけ、自動見積もりのサンプルを登録する
    store.write(|d| d.seed()).map_err(|e| e.message)?;
    // 初回だけ、データベースに既定の名前を自動で付ける(すでに名前があればそのまま)
    let default_name = format!("{} データベース", rkintone::brand());
    store.write(|d| { d.ensure_database_name(&default_name); Ok(()) }).map_err(|e| e.message)?;
    let app = router(Config { store, token, read_token, users });
    // 手元だけで待ち受ける。外へ出すときは、前に TLS を持つサーバーを置き、RKINTONE_TOKEN を設定する。
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    println!("{}: http://127.0.0.1:{port}/", rkintone::brand());
    axum::serve(listener, app).await?;
    Ok(())
}
