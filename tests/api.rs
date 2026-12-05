use axum::body::Body;
use axum::http::Request;
use axum::Router;
use rkintone::{router, store::Store, Config};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn send(app: &Router, method: &str, headers: &[(&str, &str)], body: String) -> (u16, Value) {
    let mut request = Request::post(format!("/rkintone.{method}"));
    for (k, v) in headers {
        request = request.header(*k, *v);
    }
    let response = app.clone().oneshot(request.body(Body::from(body)).unwrap()).await.unwrap();
    let status = response.status().as_u16();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

const OK: [(&str, &str); 3] = [("host", "127.0.0.1:8080"), ("content-type", "application/json"), ("x-rkintone", "1")];

async fn call(app: &Router, method: &str, body: Value) -> (u16, Value) {
    send(app, method, &OK, body.to_string()).await
}

fn sample() -> Value {
    json!({ "name": "見積", "fields": [
        { "code": "title", "label": "件名", "type": "text", "required": true },
        { "code": "price", "label": "金額", "type": "number" },
        { "code": "due", "label": "期限", "type": "date" },
        { "code": "state", "label": "状態", "type": "choice", "options": ["未", "済"] }
    ] })
}

#[tokio::test]
async fn records_are_validated_and_saved() {
    let path = std::env::temp_dir().join(format!("rkintone-test-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let app = router(Config { store: Store::open(path.clone()).unwrap(), token: None });
    assert_eq!(call(&app, "Apps/Create", sample()).await, (200, json!({ "app": 1 })));
    let add = |v: Value| call(&app, "Records/Add", json!({ "app": 1, "values": v }));
    assert_eq!(add(json!({ "title": "A", "price": "10.5", "due": "2028-02-29", "state": "未" })).await.0, 200);
    for bad in [json!({}), json!({ "title": "B", "price": "x" }), json!({ "title": "B", "due": "2026-02-29" }), json!({ "title": "B", "state": "?" }), json!({ "title": "B", "no": "1" })] {
        assert_eq!(add(bad.clone()).await.0, 400, "{bad}");
    }
    let update = |revision: u64| call(&app, "Records/Update", json!({ "app": 1, "id": 1, "revision": revision, "values": { "title": "A2" } }));
    assert_eq!(update(1).await.1["record"]["revision"], 2);
    assert_eq!(update(1).await.0, 409);
    // 保存して開き直しても残る
    let again = router(Config { store: Store::open(path.clone()).unwrap(), token: None });
    let (_, list) = call(&again, "Records/List", json!({ "app": 1, "field": "title", "equals": "A2" })).await;
    assert_eq!(list["total"], 1);
    assert_eq!(call(&again, "Records/Delete", json!({ "app": 1, "id": 1 })).await.0, 200);
    assert_eq!(call(&again, "Records/Get", json!({ "app": 1, "id": 1 })).await.0, 404);
    assert_eq!(call(&again, "Records/Nope", json!({})).await.0, 501);
    std::fs::remove_file(path).unwrap();
}

#[tokio::test]
async fn calls_from_elsewhere_are_refused() {
    let app = router(Config { store: Store::memory(), token: None });
    let body = || "{}".to_string();
    assert_eq!(send(&app, "Apps/List", &OK[..2], body()).await.0, 403);
    let evil = [("host", "evil.example"), OK[1], OK[2]];
    assert_eq!(send(&app, "Apps/List", &evil, body()).await.0, 403);
    assert_eq!(send(&app, "Apps/List", &OK, r#"{"a":1,"a":2}"#.into()).await.0, 400);
    assert_eq!(send(&app, "Apps/List", &OK, " ".repeat(70_000)).await.0, 413);

    let locked = router(Config { store: Store::memory(), token: Some("test-only".into()) });
    assert_eq!(send(&locked, "Apps/List", &OK, body()).await.0, 401);
    let auth = [OK[0], OK[1], OK[2], ("authorization", "Bearer test-only")];
    assert_eq!(send(&locked, "Apps/List", &auth, body()).await.0, 200);
}

#[test]
fn a_broken_data_file_is_not_overwritten() {
    let path = std::env::temp_dir().join(format!("rkintone-broken-{}.json", std::process::id()));
    std::fs::write(&path, "{ broken").unwrap();
    assert!(Store::open(path.clone()).is_err());
    std::fs::remove_file(path).unwrap();
}
