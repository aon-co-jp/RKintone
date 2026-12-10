//! 手で試す: cargo run --example run_script -- <lang> <file> [timeout_ms] [memory_mb]
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let lang = rkintone::script_run::Lang::parse(&a[1]).expect("lang");
    let code = std::fs::read_to_string(&a[2]).unwrap();
    let lim = rkintone::script_run::Limits { timeout_ms: a.get(3).map_or(3000, |v| v.parse().unwrap()), memory_mb: a.get(4).map_or(256, |v| v.parse().unwrap()) };
    let rec = serde_json::json!({"price": 1200});
    match rkintone::script_run::run(lang, &code, &rec, &lim, false, false) {
        Ok(o) => println!("{}", serde_json::to_string_pretty(&o).unwrap()),
        Err(e) => println!("ERR {e}"),
    }
}
