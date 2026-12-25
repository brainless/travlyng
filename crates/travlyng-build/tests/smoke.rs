//! Prove that the chosen crates compile and run under the dev profile (Cranelift).

use askama::Template;

#[derive(Template)]
#[template(source = "Hello {{ name }}!", ext = "txt")]
struct Smoke<'a> {
    name: &'a str,
}

#[test]
fn askama_renders() {
    assert_eq!(
        Smoke { name: "travlyng" }.render().unwrap(),
        "Hello travlyng!"
    );
}

#[test]
fn rusqlite_bundled_runs() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    let v: String = db
        .query_row("select sqlite_version()", [], |r| r.get(0))
        .unwrap();
    assert!(v.starts_with('3'), "unexpected sqlite version {v}");
    println!("sqlite_version = {v}");
}

#[test]
fn serde_yaml_ng_and_json_work() {
    let v: serde_yaml_ng::Value = serde_yaml_ng::from_str("a: 2026-12-25\nb: 1").unwrap();
    // Unquoted dates arrive as plain strings.
    assert_eq!(v["a"].as_str(), Some("2026-12-25"));
    assert_eq!(
        serde_json::to_string(&serde_json::json!({"b": 1})).unwrap(),
        "{\"b\":1}"
    );
}
