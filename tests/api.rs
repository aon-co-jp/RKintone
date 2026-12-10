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
    let app = router(Config { users: Default::default(), store: Store::open(path.clone()).unwrap(), token: None, read_token: None });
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
    let again = router(Config { users: Default::default(), store: Store::open(path.clone()).unwrap(), token: None, read_token: None });
    let (_, list) = call(&again, "Records/List", json!({ "app": 1, "field": "title", "equals": "A2" })).await;
    assert_eq!(list["total"], 1);
    assert_eq!(call(&again, "Records/Delete", json!({ "app": 1, "id": 1 })).await.0, 200);
    assert_eq!(call(&again, "Records/Get", json!({ "app": 1, "id": 1 })).await.0, 404);
    assert_eq!(call(&again, "Records/Nope", json!({})).await.0, 501);
    std::fs::remove_file(path).unwrap();
}

#[tokio::test]
async fn totals_are_grouped() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    call(&app, "Apps/Create", sample()).await;
    for (price, due, state) in [("0.1", "2026-01-05", "未"), ("0.2", "2026-01-31", "済"), ("", "2026-02-01", "済")] {
        call(&app, "Records/Add", json!({ "app": 1, "values": { "title": "a", "price": price, "due": due, "state": state } })).await;
    }
    let (status, all) = call(&app, "Records/Summary", json!({ "app": 1, "group": "due" })).await;
    assert_eq!(status, 200);
    assert_eq!(all["totals"]["price"], json!({ "count": 2, "sum": 0.3, "average": 0.15, "min": 0.1, "max": 0.2 }));
    assert_eq!(all["groups"][0]["key"], "2026-01");
    assert_eq!(all["groups"][1], json!({ "key": "2026-02", "count": 1, "totals": {} }));
    assert_eq!(call(&app, "Records/Summary", json!({ "app": 1, "group": "price" })).await.0, 400);
    assert_eq!(call(&app, "Records/Summary", json!({ "app": 9 })).await.0, 404);
}

#[tokio::test]
async fn merged_ranges_are_checked() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    let (_, made) = call(&app, "Sheets/Create", json!({ "name": "m" })).await;
    let layout = |merges: Value| call(&app, "Sheets/Layout", json!({ "sheet": made["sheet"], "layout": { "merges": merges } }));
    assert_eq!(layout(json!(["A1:C2", "D1:D3"])).await.0, 200);
    for bad in [json!(["A1:A1"]), json!(["C2:A1"]), json!(["A1:B2", "B2:C3"]), json!(["A1"]), json!(["A1:A999"])] {
        assert_eq!(layout(bad.clone()).await.0, 400, "{bad}");
    }
    let (_, got) = call(&app, "Sheets/Get", json!({ "sheet": made["sheet"] })).await;
    assert_eq!(got["layout"]["merges"], json!(["A1:C2", "D1:D3"]));
    let rules = |rule: Value| call(&app, "Sheets/Layout", json!({ "sheet": made["sheet"], "layout": { "rules": [rule] } }));
    assert_eq!(rules(json!({ "range": "B2:B2", "when": ">0", "fill": "#ff0000" })).await.0, 200);
    for bad in [json!({ "range": "B2", "when": ">0" }), json!({ "range": "A1:B2", "when": "" }), json!({ "range": "A1:B2", "when": "x", "fill": "red" })] {
        assert_eq!(rules(bad.clone()).await.0, 400, "{bad}");
    }
}

#[tokio::test]
async fn sites_are_checked_and_saved() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    let content = |link: &str, slug: &str| json!({ "theme": { "accent": "#2e6fba", "background": "#ffffff", "text": "#222222", "font": "sans-serif", "width": 960 }, "pages": [{ "slug": "index", "title": "t", "blocks": [{ "kind": "button", "label": "x", "link": link }] }, { "slug": slug, "title": "u" }] });
    assert_eq!(call(&app, "Sites/Create", json!({ "name": "s", "content": content("page:about", "about") })).await, (200, json!({ "site": 1 })));
    for (link, slug) in [("javascript:alert(1)", "a"), ("data:text/html,x", "a"), ("https://a b", "a"), ("", "index"), ("", "../x")] {
        assert_eq!(call(&app, "Sites/Create", json!({ "name": "s", "content": content(link, slug) })).await.0, 400, "{link} {slug}");
    }
    let save = |revision: u64| call(&app, "Sites/Save", json!({ "site": 1, "revision": revision, "name": "s2", "content": content("https://example.com/", "about") }));
    assert_eq!(save(1).await, (200, json!({ "revision": 2 })));
    assert_eq!(save(1).await.0, 409);
    let (_, exported) = call(&app, "Data/Export", json!({})).await;
    assert_eq!(exported["package"]["sites"][0]["name"], "s2");
    assert_eq!(call(&app, "Data/Import", json!({ "package": exported["package"] })).await.0, 200);
    assert_eq!(call(&app, "Sites/List", json!({})).await.1["sites"].as_array().unwrap().len(), 2);
    assert_eq!(call(&app, "Sites/Delete", json!({ "site": 1 })).await.0, 200);
    assert_eq!(call(&app, "Sites/Get", json!({ "site": 1 })).await.0, 404);
}

#[tokio::test]
async fn users_see_only_their_apps() {
    let config = json!([
        { "name": "clerk", "token_sha256": rkintone::access::hash("clerk-token-0000001"), "write": true, "apps": [1] },
        { "name": "auditor", "token_sha256": rkintone::access::hash("audit-token-0000001"), "write": false, "apps": "all" },
    ]);
    let users = rkintone::access::users(&config.to_string()).unwrap();
    let store = Store::memory();
    for n in ["a", "b"] {
        store.write(|d| d.create_app(n.into(), serde_json::from_value(sample()["fields"].clone()).unwrap())).unwrap();
    }
    let app = router(Config { store, token: Some("admin-token".into()), read_token: None, users });
    let bearer = |token: &str| format!("Bearer {token}");
    let ask = |token: &'static str, method: &'static str, body: Value| {
        let app = app.clone();
        let auth = bearer(token);
        async move { send(&app, method, &[("host", "example.com"), ("content-type", "application/json"), ("x-rkintone", "1"), ("authorization", &auth)], body.to_string()).await }
    };
    assert_eq!(ask("clerk-token-0000001", "Apps/List", json!({})).await.1, json!({ "apps": [{ "app": 1, "name": "a" }] }));
    assert_eq!(ask("clerk-token-0000001", "Records/Add", json!({ "app": 1, "values": { "title": "x" } })).await.0, 200);
    for (method, body) in [("Records/Add", json!({ "app": 2, "values": { "title": "x" } })), ("Records/List", json!({ "app": 2 })), ("Records/List", json!({})), ("Apps/Delete", json!({ "app": 1 })), ("Data/Export", json!({})), ("Media/Read", json!({ "media": 1 })), ("Sheets/List", json!({}))] {
        assert_eq!(ask("clerk-token-0000001", method, body).await.0, 403, "{method}");
    }
    assert_eq!(ask("audit-token-0000001", "Records/List", json!({ "app": 2 })).await.0, 200);
    assert_eq!(ask("audit-token-0000001", "Records/Add", json!({ "app": 1, "values": { "title": "x" } })).await.0, 403);
    assert_eq!(ask("clerk-token-0000001", "Session/Me", json!({})).await.1, json!({ "name": "clerk", "limited": true, "write": true }));
    assert_eq!(ask("audit-token-0000001", "Session/Me", json!({})).await.1, json!({ "name": "auditor", "limited": false, "write": false }));
    assert_eq!(ask("admin-token", "Session/Me", json!({})).await.1, json!({ "name": null, "limited": false, "write": true }));
    assert_eq!(ask("wrong-token", "Apps/List", json!({})).await.0, 401);
    assert_eq!(ask("admin-token", "Apps/Delete", json!({ "app": 2 })).await.0, 200);
    for bad in [json!([{ "name": "x", "token_sha256": "ab", "write": true, "apps": "all" }]), json!([{ "name": "x", "token_sha256": rkintone::access::hash("t"), "write": true }]), json!([{ "name": "x", "token_sha256": rkintone::access::hash("t"), "write": true, "apps": "*" }])] {
        assert!(rkintone::access::users(&bad.to_string()).is_err(), "{bad}");
    }
}

#[tokio::test]
async fn calls_from_elsewhere_are_refused() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    let body = || "{}".to_string();
    assert_eq!(send(&app, "Apps/List", &OK[..2], body()).await.0, 403);
    let evil = [("host", "evil.example"), OK[1], OK[2]];
    assert_eq!(send(&app, "Apps/List", &evil, body()).await.0, 403);
    assert_eq!(send(&app, "Apps/List", &OK, r#"{"a":1,"a":2}"#.into()).await.0, 400);
    assert_eq!(send(&app, "Apps/List", &OK, " ".repeat(70_000)).await.0, 413);

    let locked = router(Config { users: Default::default(), store: Store::memory(), token: Some("test-only".into()), read_token: Some("look-only".into()) });
    let read = [OK[0], OK[1], OK[2], ("authorization", "Bearer look-only")];
    assert_eq!(send(&locked, "Apps/List", &read, body()).await.0, 200);
    assert_eq!(send(&locked, "Apps/Create", &read, sample().to_string()).await.0, 403);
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

#[tokio::test]
async fn csv_is_all_or_nothing_and_safe_for_spreadsheets() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    call(&app, "Apps/Create", sample()).await;
    let import = |csv: &str| call(&app, "Records/Import", json!({ "app": 1, "csv": csv }));
    let (status, e) = import("title,price\nA,1\nB,x\n").await;
    assert_eq!(status, 400);
    assert!(e["message"].as_str().unwrap().starts_with("CSV row 3"), "{e}");
    assert_eq!(import("title\n\"open\n").await.0, 400);
    assert_eq!(import("\u{feff}title,price\r\n\"a,\"\"b\"\"\",-5\r\n=1+1,\r\n").await.1, json!({ "added": 2 }));
    let (_, out) = call(&app, "Records/Export", json!({ "app": 1 })).await;
    assert_eq!(out["csv"], "title,price,due,state\r\n\"a,\"\"b\"\"\",-5,,\r\n'=1+1,,,\r\n");
}

#[tokio::test]
async fn sheet_cells_borders_and_controls_are_checked() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    assert_eq!(call(&app, "Sheets/Create", json!({ "name": "表" })).await.1, json!({ "sheet": 1 }));
    let update = |revision: u64, cells: Value| call(&app, "Sheets/Update", json!({ "sheet": 1, "revision": revision, "cells": cells }));
    let good = json!({
        "A1": { "value": "x", "style": { "font": "Meiryo", "size": 14, "bold": true, "top": { "line": "double", "color": "#ff0000" } } },
        "Z200": { "control": { "type": "slider", "min": 0, "max": 10, "step": 1 } },
        "B2": { "control": { "type": "button", "label": "+1", "target": "A1", "amount": 1 } }
    });
    assert_eq!(update(1, good).await.1, json!({ "revision": 2 }));
    assert_eq!(update(1, json!({})).await.0, 409);
    for bad in [
        json!({ "A201": { "value": "x" } }),
        json!({ "AA1": { "value": "x" } }),
        json!({ "A01": { "value": "x" } }),
        json!({ "A1": { "style": { "font": "x;background:url(//e)" } } }),
        json!({ "A1": { "style": { "color": "red" } } }),
        json!({ "A1": { "style": { "size": 200 } } }),
        json!({ "A1": { "control": { "type": "slider", "min": 1, "max": 1, "step": 1 } } }),
        json!({ "A1": { "control": { "type": "script" } } }),
    ] {
        assert_eq!(update(2, bad.clone()).await.0, 400, "{bad}");
    }
    assert_eq!(update(2, json!({ "A1": null })).await.1, json!({ "revision": 3 }));
    let (_, got) = call(&app, "Sheets/Get", json!({ "sheet": 1 })).await;
    assert!(got["cells"]["A1"].is_null());
    assert_eq!(got["cells"]["Z200"]["control"]["type"], "slider");
    assert_eq!(call(&app, "Sheets/Delete", json!({ "sheet": 1 })).await.0, 200);
}

#[tokio::test]
async fn sheet_tabs_can_be_renamed_moved_copied_and_colored() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    for n in ["a", "b", "c"] {
        call(&app, "Sheets/Create", json!({ "name": n })).await;
    }
    call(&app, "Sheets/Update", json!({ "sheet": 1, "revision": 1, "cells": { "A1": { "value": "x" } } })).await;
    assert_eq!(call(&app, "Sheets/Move", json!({ "sheet": 3, "to": 0 })).await.0, 200);
    assert_eq!(call(&app, "Sheets/Rename", json!({ "sheet": 2, "name": " " })).await.0, 400);
    assert_eq!(call(&app, "Sheets/Rename", json!({ "sheet": 2, "name": "B" })).await.0, 200);
    assert_eq!(call(&app, "Sheets/Color", json!({ "sheet": 2, "color": "red" })).await.0, 400);
    assert_eq!(call(&app, "Sheets/Color", json!({ "sheet": 2, "color": "#00b050" })).await.0, 200);
    assert_eq!(call(&app, "Sheets/Copy", json!({ "sheet": 1, "name": "a2" })).await.1, json!({ "sheet": 4 }));
    assert_eq!(call(&app, "Sheets/Get", json!({ "sheet": 4 })).await.1["cells"]["A1"]["value"], "x");
    let (_, list) = call(&app, "Sheets/List", json!({})).await;
    let names: Vec<&str> = list["sheets"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["c", "a", "B", "a2"]);
}

#[tokio::test]
async fn templates_sample_and_packages() {
    let store = Store::memory();
    store.write(|d| d.seed()).unwrap();
    store.write(|d| d.seed()).unwrap();
    let app = router(Config { users: Default::default(), store, token: None, read_token: None });
    let (_, list) = call(&app, "Sheets/List", json!({})).await;
    assert_eq!(list["sheets"].as_array().unwrap().len(), 1);
    let (_, t) = call(&app, "Templates/List", json!({})).await;
    let builtin = t["builtin"].as_array().unwrap().clone();
    assert_eq!(builtin.len(), 24);
    // 組み込みのテンプレートは全部、保存の検査を通る内容であること
    for (i, b) in builtin.iter().enumerate() {
        let (status, made) = call(&app, "Templates/Use", json!({ "template": b["id"], "name": format!("t{i}") })).await;
        assert_eq!(status, 200, "{b}");
        let id = made["sheet"].as_u64().unwrap();
        let cells = call(&app, "Sheets/Get", json!({ "sheet": id })).await.1["cells"].clone();
        assert_eq!(call(&app, "Sheets/Update", json!({ "sheet": id, "revision": 1, "cells": cells })).await.0, 200, "{b}");
        call(&app, "Sheets/Delete", json!({ "sheet": id })).await;
    }
    assert_eq!(call(&app, "Templates/Use", json!({ "template": "nope", "name": "x" })).await.0, 404);
    assert_eq!(call(&app, "Templates/Save", json!({ "sheet": 1, "name": "mine" })).await.1, json!({ "id": 1 }));
    assert_eq!(call(&app, "Templates/Use", json!({ "template": "user:1", "name": "copy" })).await.0, 200);
    call(&app, "Apps/Create", sample()).await;
    call(&app, "Records/Add", json!({ "app": 1, "values": { "title": "A" } })).await;
    let package = call(&app, "Data/Export", json!({})).await.1["package"].clone();

    let other = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    assert_eq!(call(&other, "Data/Import", json!({ "package": package })).await.1, json!({ "apps": 1, "sheets": 2, "templates": 1 }));
    assert_eq!(call(&other, "Data/Export", json!({})).await.1["package"], package);
    // 誤りが1つでもあれば何も増えない
    let mut bad = package.clone();
    bad["templates"][0]["cells"]["A1"]["style"]["color"] = json!("red");
    assert_eq!(call(&other, "Data/Import", json!({ "package": bad })).await.0, 400);
    assert_eq!(call(&other, "Data/Export", json!({})).await.1["package"], package);
}

#[tokio::test]
async fn sheet_layout_and_formats_are_checked_and_kept() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    call(&app, "Sheets/Create", json!({ "name": "s" })).await;
    let cells = json!({ "A1": { "value": "5", "style": { "format": "yen" } } });
    assert_eq!(call(&app, "Sheets/Update", json!({ "sheet": 1, "revision": 1, "cells": cells })).await.0, 200);
    let layout = json!({ "widths": { "A": 120 }, "heights": { "2": 40 }, "freeze_rows": 1, "freeze_cols": 1, "hide_grid": true });
    assert_eq!(call(&app, "Sheets/Layout", json!({ "sheet": 1, "layout": layout })).await.0, 200);
    for bad in [json!({ "widths": { "AA": 100 } }), json!({ "widths": { "A": 5 } }), json!({ "heights": { "201": 40 } }), json!({ "freeze_rows": 11 })] {
        assert_eq!(call(&app, "Sheets/Layout", json!({ "sheet": 1, "layout": bad })).await.0, 400);
    }
    assert_eq!(call(&app, "Sheets/Copy", json!({ "sheet": 1, "name": "c" })).await.0, 200);
    assert_eq!(call(&app, "Sheets/Get", json!({ "sheet": 2 })).await.1["layout"], layout);
    let package = call(&app, "Data/Export", json!({ "sheet": 1 })).await.1["package"].clone();
    assert_eq!(call(&app, "Data/Import", json!({ "package": package })).await.0, 200);
    let imported = call(&app, "Sheets/Get", json!({ "sheet": 3 })).await.1;
    assert_eq!(imported["layout"], layout);
    assert_eq!(imported["cells"]["A1"]["style"]["format"], "yen");
}

#[tokio::test]
async fn media_is_checked_stored_in_chunks_and_pruned() {
    use base64::Engine;
    let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
    let path = std::env::temp_dir().join(format!("rkintone-media-{}.json", std::process::id()));
    let folder = std::env::temp_dir().join(format!("rkintone-media-{}.json.media", std::process::id()));
    let _ = (std::fs::remove_file(&path), std::fs::remove_dir_all(&folder));
    let app = router(Config { users: Default::default(), store: Store::open(path.clone()).unwrap(), token: Some("w".into()), read_token: Some("r".into()) });
    let headers = |t: &'static str| [("host", "x"), ("content-type", "application/json"), ("x-rkintone", "1"), ("authorization", t)];
    let w = headers("Bearer w");
    let ask = |method: &'static str, body: Value| send(&app, method, &w, body.to_string());
    let png = b"\x89PNG\r\n\x1a\n0123456789";
    for bad in [json!({ "name": "a.svg", "type": "image/svg+xml", "size": 10 }), json!({ "name": "a.png", "type": "image/png", "size": 0 }), json!({ "name": "a.png", "type": "image/png", "size": 10485761 })] {
        assert_eq!(ask("Media/Create", bad).await.0, 400);
    }
    assert_eq!(ask("Media/Create", json!({ "name": "a.png", "type": "image/png", "size": png.len() })).await.1["media"], 1);
    assert_eq!(ask("Media/Append", json!({ "media": 1, "offset": 0, "data": b64(b"<html>12") })).await.0, 400);
    assert_eq!(ask("Media/Append", json!({ "media": 1, "offset": 0, "data": b64(&png[..10]) })).await.1["received"], 10);
    assert_eq!(ask("Media/Read", json!({ "media": 1 })).await.0, 400);
    assert_eq!(ask("Media/Append", json!({ "media": 1, "offset": 0, "data": b64(&png[..10]) })).await.0, 409);
    assert_eq!(ask("Media/Append", json!({ "media": 1, "offset": 10, "data": b64(&png[10..]) })).await.1["received"], png.len());
    let r = headers("Bearer r");
    let (status, read) = send(&app, "Media/Read", &r, json!({ "media": 1 }).to_string()).await;
    assert_eq!((status, read["data"].as_str().unwrap()), (200, b64(png).as_str()));
    assert_eq!(send(&app, "Media/Delete", &r, json!({ "media": 1 }).to_string()).await.0, 403);
    // 大きな本文は Media/Append だけが受け取る
    assert_eq!(ask("Media/Create", json!({ "name": "v.mp4", "type": "video/mp4", "size": 2_000_000 })).await.1["media"], 2);
    let mut first = vec![0u8; 786_432];
    first[4..8].copy_from_slice(b"ftyp");
    assert_eq!(ask("Media/Append", json!({ "media": 2, "offset": 0, "data": b64(&first) })).await.1["received"], 786_432);
    assert_eq!(ask("Sheets/Create", json!({ "name": "x".repeat(70_000) })).await.0, 413);
    ask("Sheets/Create", json!({ "name": "s" })).await;
    let link = |provider: &str, video: &str| json!({ "A1": { "control": { "type": "link", "provider": provider, "video": video, "poster": 1 } } });
    for (p, v) in [("youtube", "\"><script>"), ("niconico", "12"), ("vimeo", "abc")] {
        assert_eq!(ask("Sheets/Update", json!({ "sheet": 1, "revision": 1, "cells": link(p, v) })).await.0, 400);
    }
    assert_eq!(ask("Sheets/Update", json!({ "sheet": 1, "revision": 1, "cells": link("youtube", "dQw4w9WgXcQ") })).await.0, 200);
    assert_eq!(ask("Media/Prune", json!({})).await.1["removed"], 1);
    assert!(folder.join("1").exists() && !folder.join("2").exists());
    // レコードの写真・動画の項目
    let fields = json!([{ "code": "p", "label": "写真", "type": "photo" }, { "code": "v", "label": "動画", "type": "video" }]);
    ask("Apps/Create", json!({ "name": "m", "fields": fields })).await;
    for bad in [json!({ "p": "x" }), json!({ "p": "youtube:dQw4w9WgXcQ" }), json!({ "v": "youtube:bad" }), json!({ "v": "http://example.com/a.mp4" })] {
        assert_eq!(ask("Records/Add", json!({ "app": 1, "values": bad })).await.0, 400);
    }
    assert_eq!(ask("Records/Add", json!({ "app": 1, "values": { "p": "1", "v": "youtube:dQw4w9WgXcQ" } })).await.0, 200);
    ask("Sheets/Delete", json!({ "sheet": 1 })).await;
    assert_eq!(ask("Media/Prune", json!({})).await.1["removed"], 0, "a record still uses the photo");
    // 別の環境へ読み込むと、番号が同じでも別の写真は指さない
    let package = ask("Data/Export", json!({ "app": 1 })).await.1["package"].clone();
    assert_eq!(package["media"][0]["name"], "a.png");
    assert_eq!(ask("Data/Import", json!({ "package": package })).await.0, 200);
    assert_eq!(ask("Records/List", json!({ "app": 2 })).await.1["records"][0]["values"]["p"], "1");
    let other = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    call(&other, "Media/Create", json!({ "name": "other.png", "type": "image/png", "size": 22 })).await;
    assert_eq!(call(&other, "Data/Import", json!({ "package": package })).await.0, 200);
    let values = call(&other, "Records/List", json!({ "app": 1 })).await.1["records"][0]["values"].clone();
    assert_eq!(values, json!({ "p": "0", "v": "youtube:dQw4w9WgXcQ" }));
    assert_eq!(ask("Media/Delete", json!({ "media": 1 })).await.0, 200);
    assert!(!folder.join("1").exists());
    let _ = (std::fs::remove_file(&path), std::fs::remove_dir_all(&folder));
}

#[tokio::test]
async fn app_templates_and_calculated_fields() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    let list = call(&app, "AppTemplates/List", json!({})).await.1["templates"].clone();
    assert_eq!(list.as_array().unwrap().len(), 24);
    assert_eq!(call(&app, "AppTemplates/Use", json!({ "template": "receiving" })).await.1, json!({ "app": 1 }));
    assert_eq!(call(&app, "AppTemplates/Use", json!({ "template": "nope" })).await.0, 404);
    let values = json!({ "検査日": "2026-12-06", "仕入先": "A社", "品番": "X-1", "検査数": "300", "不良数": "4", "不良率": "999" });
    let record = call(&app, "Records/Add", json!({ "app": 1, "values": values })).await.1["record"].clone();
    assert_eq!(record["values"]["不良率"], "1.33");
    let changed = json!({ "検査日": "2026-12-06", "仕入先": "A社", "品番": "X-1", "検査数": "0" });
    let updated = call(&app, "Records/Update", json!({ "app": 1, "id": 1, "revision": 1, "values": changed })).await.1["record"].clone();
    assert!(updated["values"].get("不良率").is_none());
    let field = |code: &str, kind: &str, options: Value| json!({ "code": code, "label": code, "type": kind, "options": options });
    for bad in [json!(["a*2"]), json!(["b"]), json!(["1+"]), json!([]), json!(["1", "2"])] {
        let fields = json!([field("b", "calc", bad), field("a", "number", json!([]))]);
        assert_eq!(call(&app, "Apps/Create", json!({ "name": "x", "fields": fields })).await.0, 400);
    }
    // 見積書は単価表と印刷範囲を持つ
    assert_eq!(call(&app, "Templates/Use", json!({ "template": "auto_quote", "name": "q" })).await.0, 200);
    let sheet = call(&app, "Sheets/Get", json!({ "sheet": 1 })).await.1;
    assert_eq!(sheet["layout"]["print"], "A1:E26");
    assert_eq!(sheet["cells"]["G9"]["value"], "基本設計");
    assert!(sheet["cells"]["B9"]["value"].as_str().unwrap().contains("VLOOKUP(A9,$G$9:$H$28"));
}

#[tokio::test]
async fn code_generation_splits_or_joins_and_escapes() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    call(&app, "Apps/Create", json!({ "name": "</script><b>x", "fields": [{ "code": "t", "label": "件名", "type": "text" }] })).await;
    let ask = |targets: Value, layout: &str, languages: Value| call(&app, "Code/Generate", json!({ "app": 1, "targets": targets, "layout": layout, "languages": languages }));
    let (status, split) = ask(json!(["html", "typescript", "python"]), "split", json!(["ja", "en"])).await;
    assert_eq!(status, 200, "{split}");
    let names: Vec<&String> = split["files"].as_object().unwrap().keys().collect();
    assert_eq!(names, ["README.md", "app.js", "app.json", "app.ts", "index.html", "main.py", "requirements.txt", "schema.sql", "style.css", "tsconfig.json"]);
    assert!(!split["files"]["index.html"].as_str().unwrap().contains("</script><b>"));
    assert_eq!(split["files"]["schema.sql"], "CREATE TABLE app1 (id BIGINT PRIMARY KEY, f0 TEXT)\n");
    let (status, served) = ask(json!(["rust", "go"]), "split", json!(["ja"])).await;
    assert_eq!(status, 200, "{served}");
    let names: Vec<&String> = served["files"].as_object().unwrap().keys().collect();
    assert_eq!(names, ["Cargo.toml", "README.md", "app.js", "app.json", "go.mod", "index.html", "main.go", "src/main.rs", "style.css"]);
    assert!(served["files"]["src/main.rs"].as_str().unwrap().contains("127.0.0.1:8000") && served["files"]["main.go"].as_str().unwrap().contains("127.0.0.1:8000"));
    let (_, single) = ask(json!(["html"]), "single", json!(["ko"])).await;
    let files = single["files"].as_object().unwrap();
    assert_eq!(files.keys().collect::<Vec<_>>(), ["README.md", "index.html"]);
    assert!(files["index.html"].as_str().unwrap().contains("app.Records/"));
    assert_eq!(ask(json!([]), "single", json!(["ja"])).await.0, 400);
    assert_eq!(ask(json!(["html"]), "single", json!(["xx"])).await.0, 400);
    call(&app, "Sheets/Create", json!({ "name": "s" })).await;
    let (status, sheet) = call(&app, "Code/Generate", json!({ "sheet": 1, "targets": ["html"], "layout": "single", "languages": ["ja"] })).await;
    assert_eq!(status, 200);
    assert!(sheet["files"]["index.html"].as_str().unwrap().contains("function display"));
}

#[tokio::test]
async fn records_move_through_a_process() {
    let users = rkintone::access::users(&json!([
        { "name": "staff", "token_sha256": rkintone::access::hash("staff-token-000000"), "write": true, "apps": [1] },
        { "name": "boss", "token_sha256": rkintone::access::hash("boss-token-0000000"), "write": true, "apps": [1] }
    ]).to_string()).unwrap();
    let app = router(Config { users, store: Store::memory(), token: Some("admin-token-000000".into()), read_token: None });
    let as_user = |token: &'static str, method: &'static str, body: Value| {
        let app = app.clone();
        async move {
            let bearer = format!("Bearer {token}");
            let headers = [OK[0], OK[1], OK[2], ("authorization", bearer.as_str())];
            send(&app, method, &headers, body.to_string()).await
        }
    };
    let admin = "admin-token-000000";
    assert_eq!(as_user(admin, "Apps/Create", sample()).await.0, 200);
    let process = json!({ "statuses": ["下書き", "申請中", "承認"], "locked": ["承認"], "actions": [
        { "name": "申請", "from": "下書き", "to": "申請中" },
        { "name": "承認する", "from": "申請中", "to": "承認", "by": ["boss"] }
    ] });
    let bad = json!({ "statuses": ["a"], "actions": [{ "name": "x", "from": "a", "to": "b" }] });
    assert_eq!(as_user(admin, "Process/Set", json!({ "app": 1, "process": bad })).await.0, 400);
    assert_eq!(as_user("staff-token-000000", "Process/Set", json!({ "app": 1 })).await.0, 403);
    assert_eq!(as_user(admin, "Process/Set", json!({ "app": 1, "process": process })).await.0, 200);
    assert_eq!(as_user("staff-token-000000", "Records/Add", json!({ "app": 1, "values": { "title": "稟議" } })).await.0, 200);
    let act = |action: &str, revision: u64| json!({ "app": 1, "id": 1, "revision": revision, "action": action });
    assert_eq!(as_user("staff-token-000000", "Records/Act", act("承認する", 1)).await.0, 400);
    assert_eq!(as_user("staff-token-000000", "Records/Act", act("申請", 1)).await.1["record"]["status"], "申請中");
    assert_eq!(as_user("staff-token-000000", "Records/Act", act("承認する", 2)).await.0, 403);
    assert_eq!(as_user("boss-token-0000000", "Records/Act", act("承認する", 1)).await.0, 409);
    let (_, done) = as_user("boss-token-0000000", "Records/Act", act("承認する", 2)).await;
    assert_eq!(done["record"]["history"][1]["by"], "boss");
    let update = json!({ "app": 1, "id": 1, "revision": 3, "values": { "title": "x" } });
    assert_eq!(as_user(admin, "Records/Update", update).await.0, 403);
    assert_eq!(as_user(admin, "Records/Delete", json!({ "app": 1, "id": 1 })).await.0, 403);
    // 書き出して読み込むと、設定と状態も移る
    let (_, out) = as_user(admin, "Data/Export", json!({ "app": 1 })).await;
    assert_eq!(as_user(admin, "Data/Import", json!({ "package": out["package"] })).await.0, 200);
    let (_, copy) = as_user(admin, "Records/Get", json!({ "app": 2, "id": 1 })).await;
    assert_eq!(copy["record"]["status"], "承認");
}

#[tokio::test]
async fn saved_views_filter_and_sort() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    call(&app, "Apps/Create", sample()).await;
    for (title, price) in [("b", "9"), ("a", "100"), ("c", ""), ("d", "20")] {
        call(&app, "Records/Add", json!({ "app": 1, "values": { "title": title, "price": price } })).await;
    }
    let set = |views: Value| call(&app, "Views/Set", json!({ "app": 1, "views": views }));
    assert_eq!(set(json!([{ "name": "x", "sort": "no" }])).await.0, 400);
    assert_eq!(set(json!([{ "name": "x" }, { "name": "x" }])).await.0, 400);
    let views = json!([{ "name": "高い順", "sort": "price", "desc": true }, { "name": "10超", "filters": [{ "field": "price", "op": "gt", "value": "10" }], "sort": "price" }]);
    assert_eq!(set(views).await.0, 200);
    let titles = |view: &'static str| {
        let app = app.clone();
        async move {
            let (_, out) = call(&app, "Records/List", json!({ "app": 1, "view": view })).await;
            out["records"].as_array().unwrap().iter().map(|r| r["values"]["title"].as_str().unwrap().to_string()).collect::<Vec<_>>()
        }
    };
    assert_eq!(titles("高い順").await, ["a", "d", "b", "c"]);
    assert_eq!(titles("10超").await, ["d", "a"]);
    assert_eq!(call(&app, "Records/List", json!({ "app": 1, "view": "無い" })).await.0, 404);
    let (_, out) = call(&app, "Data/Export", json!({ "app": 1 })).await;
    call(&app, "Data/Import", json!({ "package": out["package"] })).await;
    assert_eq!(call(&app, "Apps/Get", json!({ "app": 2 })).await.1["views"][1]["name"], "10超");
}

#[tokio::test]
async fn comments_stay_with_records() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: Some("admin-token-000000".into()), read_token: Some("read-token-0000000".into()) });
    let ask = |token: &'static str, method: &'static str, body: Value| {
        let app = app.clone();
        async move {
            let bearer = format!("Bearer {token}");
            let headers = [OK[0], OK[1], OK[2], ("authorization", bearer.as_str())];
            send(&app, method, &headers, body.to_string()).await
        }
    };
    let admin = "admin-token-000000";
    ask(admin, "Apps/Create", sample()).await;
    ask(admin, "Records/Add", json!({ "app": 1, "values": { "title": "a" } })).await;
    let post = |text: &str| json!({ "app": 1, "id": 1, "text": text });
    assert_eq!(ask("read-token-0000000", "Records/Comment", post("x")).await.0, 403);
    assert_eq!(ask(admin, "Records/Comment", post("  ")).await.0, 400);
    let (_, out) = ask(admin, "Records/Comment", post("確認しました")).await;
    assert_eq!(out["record"]["revision"], 1);
    let (_, data) = ask(admin, "Data/Export", json!({ "app": 1 })).await;
    ask(admin, "Data/Import", json!({ "package": data["package"] })).await;
    assert_eq!(ask(admin, "Records/Get", json!({ "app": 2, "id": 1 })).await.1["record"]["comments"][0]["text"], "確認しました");
}

#[tokio::test]
async fn charts_are_kept_with_sheets() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    let (_, made) = call(&app, "Sheets/Create", json!({ "name": "c" })).await;
    let layout = |charts: Value| call(&app, "Sheets/Layout", json!({ "sheet": made["sheet"], "layout": { "charts": charts } }));
    assert_eq!(layout(json!([{ "range": "A1:B3", "kind": "pie" }])).await.0, 200);
    for bad in [json!([{ "range": "B3:A1", "kind": "bar" }]), json!([{ "range": "A1:B2", "kind": "area" }]), json!(vec![json!({ "range": "A1:B2", "kind": "bar" }); 13])] {
        assert_eq!(layout(bad.clone()).await.0, 400, "{bad}");
    }
    assert_eq!(call(&app, "Sheets/Get", json!({ "sheet": made["sheet"] })).await.1["layout"]["charts"][0]["kind"], "pie");
}

#[tokio::test]
async fn sites_can_hold_entry_and_board_blocks() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    let block = |kind: &str| json!({ "kind": kind, "title": "t", "app": 1 });
    let content = json!({ "theme": { "accent": "#2e6fba", "background": "#ffffff", "text": "#222222", "font": "sans-serif", "width": 960 }, "pages": [{ "slug": "index", "title": "ホーム", "blocks": [block("entry"), block("board")] }], "footer": "" });
    assert_eq!(call(&app, "Sites/Create", json!({ "name": "s", "content": content })).await, (200, json!({ "site": 1 })));
    let (_, got) = call(&app, "Sites/Get", json!({ "site": 1 })).await;
    assert_eq!(got["content"]["pages"][0]["blocks"][1]["kind"], "board");
}

#[tokio::test]
async fn the_database_has_a_default_name_that_can_be_changed_and_cleared() {
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    call(&app, "Apps/Create", json!({ "name": "a", "fields": [{ "code": "t", "label": "t", "type": "text", "required": false, "options": [] }] })).await;
    let (status, info) = call(&app, "Database/Get", json!({})).await;
    assert_eq!(status, 200);
    assert_eq!(info["apps"], 1);
    assert_eq!(call(&app, "Database/Rename", json!({ "name": "会社の顧客" })).await.0, 200);
    assert_eq!(call(&app, "Database/Get", json!({})).await.1["name"], "会社の顧客");
    assert_eq!(call(&app, "Database/Rename", json!({ "name": "  " })).await.0, 400);
    assert_eq!(call(&app, "Database/Clear", json!({ "confirm": "違う" })).await.0, 400);
    assert_eq!(call(&app, "Database/Clear", json!({ "confirm": "会社の顧客" })).await.0, 200);
    assert_eq!(call(&app, "Database/Get", json!({})).await.1["apps"], 0);
}

#[tokio::test]
async fn an_access_import_of_something_else_is_refused_and_changes_nothing() {
    use base64::Engine;
    let app = router(Config { users: Default::default(), store: Store::memory(), token: None, read_token: None });
    let data = base64::engine::general_purpose::STANDARD.encode(b"this is not an Access file at all");
    assert_eq!(call(&app, "Access/Import", json!({ "data_base64": data })).await.0, 400);
    assert_eq!(call(&app, "Access/Import", json!({ "data_base64": "!!!" })).await.0, 400);
    assert_eq!(call(&app, "Database/Get", json!({})).await.1["apps"], 0);
}

#[test]
fn a_custom_storage_backend_receives_every_saved_change() {
    use rkintone::store::Backend;
    use std::sync::{Arc, Mutex};
    struct Memory(Arc<Mutex<Option<String>>>);
    impl Backend for Memory {
        fn load(&self) -> Result<Option<String>, String> {
            Ok(self.0.lock().unwrap().clone())
        }
        fn save(&self, text: &str) -> Result<(), String> {
            *self.0.lock().unwrap() = Some(text.to_string());
            Ok(())
        }
        fn name(&self) -> &'static str {
            "memory"
        }
    }
    let cell = Arc::new(Mutex::new(None));
    let store = Store::with_backend(Box::new(Memory(cell.clone()))).unwrap();
    store.write(|d| d.create_app("A".into(), vec![rkintone::store::Field { code: "t".into(), label: "T".into(), kind: rkintone::store::FieldType::Text, required: false, options: Vec::new() }])).unwrap();
    assert!(cell.lock().unwrap().as_deref().unwrap().contains("\"A\""));
    let again = Store::with_backend(Box::new(Memory(cell))).unwrap();
    assert!(again.read(|d| d.app(1).map(|a| a.name.clone())).unwrap() == "A");
}

#[test]
fn the_storage_name_chooses_json_and_refuses_the_rest_loudly() {
    let dir = std::env::temp_dir().join(format!("rk-storage-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(Store::open_named("", dir.join("a.json")).is_ok());
    assert!(Store::open_named("JSON", dir.join("b.json")).is_ok());
    assert!(Store::open_named("mongodb", dir.join("c.json")).err().unwrap().contains("not implemented"));
    assert!(Store::open_named("nope", dir.join("d.json")).err().unwrap().contains("unknown"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn scripts_convert_and_run_is_off_by_default() {
    let path = std::env::temp_dir().join(format!("rkintone-test-scripts-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let app = router(Config { users: Default::default(), store: Store::open(path.clone()).unwrap(), token: None, read_token: None });
    let (status, body) = call(&app, "Scripts/Convert", json!({ "from": "vba", "to": "python", "source": "Sub A()
  Debug.Print 1 + 2
End Sub
" })).await;
    assert_eq!(status, 200, "{body}");
    assert!(body["code"].as_str().unwrap().contains("def u_a(rec):"));
    let (status, _) = call(&app, "Scripts/Convert", json!({ "from": "cobol", "to": "python", "source": "" })).await;
    assert_eq!(status, 400);
    if std::env::var("RKINTONE_SCRIPTS").is_err() {
        let (status, body) = call(&app, "Scripts/Run", json!({ "lang": "python", "code": "print(1)" })).await;
        assert_eq!(status, 400, "{body}");
        assert_eq!(body["code"], "failed_precondition");
    }
    let _ = std::fs::remove_file(&path);
}
