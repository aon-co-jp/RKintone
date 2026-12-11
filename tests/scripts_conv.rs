//! VBA・Kintone JS → Python・Rust 変換の結果一致と、スクリプト実行の制限の試験。
//! Mojo(WSL)は時間がかかるため tests/scripts/verify.sh で確かめる。
use rkintone::script_conv::{convert, Lang};
use rkintone::script_run;
use std::path::PathBuf;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/scripts")
}

fn record(name: &str) -> serde_json::Map<String, serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(dir().join(name)).unwrap()).unwrap()
}

fn expected() -> String {
    std::fs::read_to_string(dir().join("expected.txt")).unwrap().replace("\r\n", "\n")
}

fn have(cmd: &str) -> bool {
    std::process::Command::new(cmd).arg("--version").output().is_ok()
}

fn lim() -> script_run::Limits {
    script_run::Limits { timeout_ms: 20_000, memory_mb: 512 }
}

#[test]
fn converted_python_and_rust_match_original() {
    let cases = [("vba", "order.bas", "rec_vba.json"), ("kintone-js", "order.js", "rec_js.json")];
    for (from, file, rec) in cases {
        let src = std::fs::read_to_string(dir().join(file)).unwrap();
        for (to, lang) in [(Lang::Python, script_run::Lang::Python), (Lang::Rust, script_run::Lang::Rust)] {
            let code = convert(from, &src, to, None, &record(rec)).unwrap();
            let tool = if lang == script_run::Lang::Python { if cfg!(windows) { "python" } else { "python3" } } else { "rustc" };
            if !have(tool) {
                eprintln!("skip {from} -> {to:?}: {tool} not found");
                continue;
            }
            let out = script_run::run(lang, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
            assert_eq!(out.stdout.replace("\r\n", "\n"), expected(), "{from} -> {to:?}: {}", out.stderr);
        }
        // Mojo は文字として出せることだけ確かめる
        assert!(convert(from, &src, Lang::Mojo, None, &record(rec)).unwrap().contains("def main() raises:"));
    }
}

#[test]
fn unsupported_code_is_an_error_with_a_line() {
    let e = convert("vba", "Sub A()\n  Set x = CreateObject(\"a\")\nEnd Sub\n", Lang::Python, None, &Default::default()).unwrap_err();
    assert!(e.starts_with("line 2"), "{e}");
    let e = convert("kintone-js", "kintone.events.on('a', function (event) {\n  fetch('x');\n});\n", Lang::Python, None, &Default::default()).unwrap_err();
    assert!(e.contains("fetch"), "{e}");
}

#[test]
fn sandbox_denies_files_network_and_long_runs() {
    assert!(script_run::check_rust("fn main(){ let _ = std::fs::read(\"x\"); }").is_err());
    assert!(script_run::check_rust("use std::net::TcpStream; fn main(){}").is_err());
    assert!(script_run::check_rust("fn main(){ unsafe {} }").is_err());
    assert!(script_run::check_rust("fn main(){ println!(\"{}\", 6*7); }").is_ok());
    assert!(script_run::check_mojo("def main():\n    var f = open('/etc/passwd', 'r')\n").is_err());
    assert!(script_run::check_mojo("from python import Python\n").is_err());
    let py = if cfg!(windows) { "python" } else { "python3" };
    if !have(py) {
        return;
    }
    let short = script_run::Limits { timeout_ms: 5000, memory_mb: 256 };
    let file = script_run::run(script_run::Lang::Python, "open('secret.txt', 'w').write('x')\n", &serde_json::json!({}), &short, false, false).unwrap();
    assert!(file.stderr.contains("file access is disabled"), "{}", file.stderr);
    let net = script_run::run(script_run::Lang::Python, "import socket\n", &serde_json::json!({}), &short, false, false).unwrap();
    assert!(net.stderr.contains("disabled"), "{}", net.stderr);
    let looped = script_run::run(script_run::Lang::Python, "while True:\n    pass\n", &serde_json::json!({}), &short, false, false).unwrap();
    assert!(looped.timed_out);
    let mem = script_run::run(script_run::Lang::Python, "x = bytearray(600 * 1024 * 1024)\nprint(len(x))\n", &serde_json::json!({}), &short, false, false).unwrap();
    assert!(!mem.stdout.contains("629145600"), "memory limit not applied");
    let ok = script_run::run(script_run::Lang::Python, "print(record['price'] * 2)\n", &serde_json::json!({"price": 21}), &lim(), false, false).unwrap();
    assert_eq!(ok.stdout.trim(), "42", "{ok:?}");
}

#[test]
fn vba_with_block_reads_and_writes_the_record() {
    let src = "Sub A()\n  With rs\n    .Edit\n    .total = .price * 2\n    !note = \"ok\"\n    .Update\n  End With\nEnd Sub\n";
    let code = convert("vba", src, Lang::Python, None, &serde_json::from_str(r#"{"price":21}"#).unwrap()).unwrap();
    if !have(if cfg!(windows) { "python" } else { "python3" }) {
        return;
    }
    let out = script_run::run(script_run::Lang::Python, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert_eq!(out.stdout.replace("\r\n", "\n"), "--- record\nnote=ok\nprice=21\ntotal=42\n", "{}", out.stderr);
}

#[test]
fn arrays_convert_and_check_bounds() {
    let rec: serde_json::Map<String, serde_json::Value> = serde_json::from_str(r#"{"price":21}"#).unwrap();
    // ReDim Preserve と配列の丸ごとの受け渡しは断る / refused forms
    assert!(convert("vba", "Sub A()\n  Dim a(3)\n  ReDim Preserve a(5)\nEnd Sub\n", Lang::Python, None, &rec).is_err());
    assert!(convert("kintone-js", "kintone.events.on('x', function (event) {\n  const a = [1];\n  const b = a;\n  return event;\n});\n", Lang::Python, None, &rec).is_err());
    let src = "Sub A()\n  Dim a(1 To 2)\n  a(2) = rs!price\n  rs!total = a(2) * UBound(a)\n  a(3) = 1\nEnd Sub\n";
    let code = convert("vba", src, Lang::Python, None, &rec).unwrap();
    if !have(if cfg!(windows) { "python" } else { "python3" }) {
        return;
    }
    let out = script_run::run(script_run::Lang::Python, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert!(out.stderr.contains("out of range"), "{}", out.stderr);
}

#[test]
fn on_error_goto_is_converted_and_unsupported_forms_are_refused() {
    let rec: serde_json::Map<String, serde_json::Value> = serde_json::from_str(r#"{"price":21}"#).unwrap();
    for bad in [
        "Sub A()\n  On Error GoTo 0\nEnd Sub\n",
        "Sub A()\n  On Error GoTo L\n  rs!x = 1\nEnd Sub\n",
        "Sub A()\n  On Error GoTo L\nL:\n  Resume Next\nEnd Sub\n",
        "Sub A()\n  If True Then\n    On Error GoTo L\n  End If\nL:\nEnd Sub\n",
    ] {
        assert!(convert("vba", bad, Lang::Python, None, &rec).is_err(), "{bad}");
    }
    let src = "Sub A()\n  On Error GoTo H\n  Err.Raise 13, , \"bad\"\n  rs!x = 1\n  Exit Sub\nH:\n  rs!n = Err.Number\n  rs!d = Err.Description\nEnd Sub\n";
    let code = convert("vba", src, Lang::Python, None, &rec).unwrap();
    if !have(if cfg!(windows) { "python" } else { "python3" }) {
        return;
    }
    let out = script_run::run(script_run::Lang::Python, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert_eq!(out.stdout.replace("\r\n", "\n"), "--- record\nd=bad\nn=13\nprice=21\n", "{}", out.stderr);
}

#[test]
fn exit_for_and_break_leave_only_the_loop() {
    let rec: serde_json::Map<String, serde_json::Value> = serde_json::from_str(r#"{"price":21}"#).unwrap();
    assert!(convert("vba", "Sub A()\n  Exit For\nEnd Sub\n", Lang::Python, None, &rec).is_err());
    assert!(convert("kintone-js", "kintone.events.on('x', function (event) {\n  break;\n  return event;\n});\n", Lang::Python, None, &rec).is_err());
    let src = "Sub A()\n  Dim i As Integer, s As String\n  For i = 1 To 9\n    If i = 3 Then\n      Exit For\n    End If\n    s = s & i\n  Next i\n  rs!s = s & \"/\" & i\nEnd Sub\n";
    let code = convert("vba", src, Lang::Python, None, &rec).unwrap();
    if !have(if cfg!(windows) { "python" } else { "python3" }) {
        return;
    }
    let out = script_run::run(script_run::Lang::Python, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert_eq!(out.stdout.replace("\r\n", "\n"), "--- record\nprice=21\ns=12/3\n", "{}", out.stderr);
}

#[test]
fn select_case_try_catch_and_resume_next() {
    let rec: serde_json::Map<String, serde_json::Value> = serde_json::from_str(r#"{"price":21}"#).unwrap();
    let js = |body: &str| format!("kintone.events.on('x', function (event) {{\n{body}\n  return event;\n}});\n");
    assert!(convert("kintone-js", &js("try {\n} catch (e) {\n} finally {\n}"), Lang::Python, None, &rec).is_err());
    assert!(convert("kintone-js", &js("try {\n} catch (e) {\n  let x = e.stack;\n}"), Lang::Python, None, &rec).is_err());
    assert!(convert("kintone-js", &js("let i = 0;\nwhile (true) {\n  try {\n    break;\n  } catch (e) {\n  }\n}"), Lang::Python, None, &rec).is_err());
    assert!(convert("vba", "Sub A()\n  On Error Resume Next\n  On Error GoTo L\nL:\nEnd Sub\n", Lang::Python, None, &rec).is_err());
    let src = "Sub A()\n  Dim k As String\n  Select Case rs!price\n    Case < 10\n      k = \"low\"\n    Case 20, 21\n      k = \"hit\"\n    Case Else\n      k = \"else\"\n  End Select\n  On Error Resume Next\n  Err.Raise 7\n  rs!k = k & Err.Number\nEnd Sub\n";
    let code = convert("vba", src, Lang::Python, None, &rec).unwrap();
    if !have(if cfg!(windows) { "python" } else { "python3" }) {
        return;
    }
    let out = script_run::run(script_run::Lang::Python, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert_eq!(out.stdout.replace("\r\n", "\n"), "--- record\nk=hit7\nprice=21\n", "{}", out.stderr);
}

#[test]
fn string_functions_and_switch_edges() {
    let rec: serde_json::Map<String, serde_json::Value> = serde_json::from_str(r#"{"name":"abcabc"}"#).unwrap();
    let js = |body: &str| format!("kintone.events.on('x', function (event) {{\n  const record = event.record;\n{body}\n  return event;\n}});\n");
    // 落ちる case と、引数の数の違いは断る / fall-through and wrong arity are refused
    assert!(convert("kintone-js", &js("switch (1) {\n  case 1:\n    record.a.value = 1;\n  case 2:\n    record.a.value = 2;\n    break;\n}"), Lang::Python, None, &rec).is_err());
    assert!(convert("vba", "Sub A()\n  rs!x = Mid(rs!name)\nEnd Sub\n", Lang::Python, None, &rec).is_err());
    let src = js("  const s = record.name.value;\n  record.a.value = s.slice(-2, -1);\n  record.b.value = s.substring(4, 1);\n  record.c.value = s.replace('b', 'X');\n  record.d.value = s.indexOf('z');\n  switch (s.length) {\n    case 5:\n    case 6:\n      record.e.value = 'six';\n      break;\n    default:\n      record.e.value = 'other';\n  }");
    let code = convert("kintone-js", &src, Lang::Python, None, &rec).unwrap();
    let vba = convert("vba", "Sub A()\n  On Error GoTo H\n  rs!x = Left(rs!name, -1)\n  Exit Sub\nH:\n  rs!x = Err.Number\nEnd Sub\n", Lang::Python, None, &rec).unwrap();
    if !have(if cfg!(windows) { "python" } else { "python3" }) {
        return;
    }
    let out = script_run::run(script_run::Lang::Python, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert_eq!(out.stdout.replace("\r\n", "\n"), "--- record\na=b\nb=bca\nc=aXcabc\nd=-1\ne=six\nname=abcabc\n", "{}", out.stderr);
    let out = script_run::run(script_run::Lang::Python, &vba, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert_eq!(out.stdout.replace("\r\n", "\n"), "--- record\nname=abcabc\nx=5\n", "{}", out.stderr);
}

#[test]
fn date_functions_edges_and_refusals() {
    let rec: serde_json::Map<String, serde_json::Value> = serde_json::from_str(r#"{"name":"x"}"#).unwrap();
    let sub = |body: &str| format!("Sub A()\n{body}\nEnd Sub\n");
    // setHours と、引数 2 つの new Date は断る / setHours and 2-argument new Date are refused
    assert!(convert("kintone-js", "kintone.events.on('x', function (event) {\n  const d = new Date();\n  d.setHours(1);\n  return event;\n});\n", Lang::Python, None, &rec).is_err());
    assert!(convert("kintone-js", "kintone.events.on('x', function (event) {\n  const d = new Date(2026, 1);\n  return event;\n});\n", Lang::Python, None, &rec).is_err());
    let code = convert(
        "vba",
        &sub("  On Error GoTo H\n  rs!a = DateAdd(\"m\", 1, \"2026/03/31\")\n  rs!b = Weekday(\"2026-12-13\")\n  rs!c = DateDiff(\"q\", \"2026-03-31\", \"2026-04-01\")\n  rs!e = DateAdd(\"zz\", 1, \"2026-01-01\")\n  Exit Sub\nH:\n  rs!e = Err.Number"),
        Lang::Python,
        None,
        &rec,
    )
    .unwrap();
    if !have(if cfg!(windows) { "python" } else { "python3" }) {
        return;
    }
    let out = script_run::run(script_run::Lang::Python, &code, &serde_json::json!({}), &lim(), false, false).unwrap();
    assert_eq!(out.stdout.replace("\r\n", "\n"), "--- record\na=2026-04-30\nb=1\nc=1\ne=5\nname=x\n", "{}", out.stderr);
}
