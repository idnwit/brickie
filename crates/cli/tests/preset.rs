//! `brickie preset` prints the embedded guides and works anywhere, without a config or cache.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    let dir = tempfile::tempdir().unwrap();
    Command::new(env!("CARGO_BIN_EXE_brickie"))
        .arg("preset")
        .args(args)
        .current_dir(dir.path())
        .output()
        .unwrap()
}

#[test]
fn list_names_every_preset() {
    let out = run(&[]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.lines().any(|l| l.starts_with("onion-kit  ")));
}

#[test]
fn show_prints_the_markdown() {
    let out = run(&["onion-kit"]);
    assert!(out.status.success());
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .starts_with("# onion-kit")
    );
}

#[test]
fn unknown_preset_exits_2_and_names_the_available_ones() {
    let out = run(&["nope"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("nope") && err.contains("onion-kit"));
}
