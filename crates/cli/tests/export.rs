//! `brickie export` on a hand-built two-level cache: writes a standalone SVG without a server.

use serde_json::{Value, json};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_brickie");

const ROOT: &str = r#"
[[brick]]
name = "web"
path = "ws/crates/web"
tags = ["app"]

[[brick]]
name = "core"
members = ["core"]
tags = ["core"]
"#;

const WEB: &str = r#"
exports = ["api"]

[[brick]]
name = "api"
members = ["web-api"]

[[brick]]
name = "ui"
members = ["web-ui"]
"#;

fn edge(from: &str, to: &str) -> Value {
    json!({"from": format!("{from}::m"), "to": format!("{to}::m"), "kind": "uses",
           "scope": "prod", "line": 2, "col": 1, "end_col": 5, "symbol": "x", "written": "x"})
}

fn site() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let crates: [(&str, &str, Vec<Value>); 3] = [
        ("web-api", "crates/web/api", vec![edge("web-api", "core")]),
        ("web-ui", "crates/web/ui", vec![edge("web-ui", "web-api")]),
        ("core", "crates/core", vec![]),
    ];
    let ws = dir.path().join("ws");
    let (mut files, mut modules, mut list) = (serde_json::Map::new(), vec![], vec![]);
    for (pkg, d, edges) in crates {
        let path = format!("{d}/src/m.rs");
        let text = "// m\n";
        std::fs::create_dir_all(ws.join(d).join("src")).unwrap();
        std::fs::write(ws.join(&path), text).unwrap();
        files.insert(
            path.clone(),
            json!({"sha256": brickie_facts::sha256_hex(text.as_bytes()), "compiled": true,
                   "size": text.len(), "lines": 1, "scope": "prod",
                   "module": format!("{pkg}::m"), "functions": [], "edges": edges, "items": []}),
        );
        modules.push(json!({"id": format!("{pkg}::m"), "crate": pkg, "file": path, "line": 1}));
        list.push(
            json!({"id": pkg, "package": pkg, "version": "0.1.0", "target": pkg,
                   "kind": "lib", "root": format!("{d}/src/lib.rs"), "dir": d}),
        );
    }
    let cache = json!({
        "schema_version": brickie_facts::SCHEMA_VERSION, "tool_version": "0",
        "rust_analyzer": "0", "workspace_root": ws.display().to_string(), "git": null,
        "crates": list, "modules": modules, "files": files,
    });
    std::fs::write(dir.path().join("brickie.toml"), ROOT).unwrap();
    std::fs::write(ws.join("crates/web/brickie.toml"), WEB).unwrap();
    std::fs::create_dir_all(dir.path().join(".brickie")).unwrap();
    std::fs::write(dir.path().join(".brickie/cache.json"), cache.to_string()).unwrap();
    dir
}

fn run(dir: &tempfile::TempDir, out: &str, args: &[&str]) -> std::process::Output {
    let config = dir.path().join("brickie.toml");
    let mut cmd = Command::new(BIN);
    cmd.arg("export")
        .arg(dir.path().join(out))
        .arg("--config")
        .arg(config)
        .args(args);
    cmd.output().unwrap()
}

#[test]
fn export_writes_a_standalone_svg() {
    let dir = site();
    let out = dir.path().join("canvas.svg");
    let got = run(&dir, "canvas.svg", &[]);
    assert!(
        got.status.success(),
        "{}",
        String::from_utf8_lossy(&got.stderr)
    );
    let svg = std::fs::read_to_string(&out).unwrap();
    assert!(svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(svg.contains("brickie architecture canvas: root"), "{svg}");
    assert!(svg.contains("class=\"node"), "{svg}");
    assert!(svg.contains("<script>"), "{svg}");
    assert!(svg.contains("class=\"xhint\""), "{svg}");
    assert!(svg.contains("class=\"lv\" data-lv=\"root\""), "{svg}");
    assert!(svg.contains("data-lv=\"root/web\""), "{svg}");
    assert!(svg.contains("style=\"display:none\""), "{svg}");
    assert!(svg.contains("data-t=\"translate("), "{svg}");
    assert!(!svg.contains("data-id="), "{svg}");
}

#[test]
fn export_follows_level_and_rejects_bad_options() {
    let dir = site();
    let got = run(&dir, "web.svg", &["--level", "web"]);
    assert!(
        got.status.success(),
        "{}",
        String::from_utf8_lossy(&got.stderr)
    );
    let svg = std::fs::read_to_string(dir.path().join("web.svg")).unwrap();
    assert!(
        svg.contains("brickie architecture canvas: root/web"),
        "{svg}"
    );
    assert!(svg.contains("class=\"node"), "{svg}");

    let bad = run(&dir, "bad.svg", &["--preset", "nope"]);
    assert!(!bad.status.success());
    assert!(
        String::from_utf8_lossy(&bad.stderr).contains("unknown preset `nope`"),
        "{}",
        String::from_utf8_lossy(&bad.stderr)
    );

    let bad = run(&dir, "bad.svg", &["--level", "nope"]);
    assert!(!bad.status.success());
    assert!(
        String::from_utf8_lossy(&bad.stderr).contains("unknown level `root/nope`"),
        "{}",
        String::from_utf8_lossy(&bad.stderr)
    );
}
