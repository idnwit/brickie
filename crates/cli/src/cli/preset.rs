//! `brickie preset`: built-in architecture presets, Markdown guides embedded in the binary.
//! A preset is a principle guide an agent reads to write the project's own rules; it is never
//! included or enforced.

use anyhow::Result;

/// Registered presets as (name, Markdown). Adding a preset is one line.
pub const PRESETS: &[(&str, &str)] = &[(
    "onion-kit",
    include_str!("../../../../docs/presets/onion-kit.md"),
)];

/// The text after `> ` on the first line that starts with it.
fn summary(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.strip_prefix("> "))
        .unwrap_or("")
        .trim()
}

fn list_lines() -> Vec<String> {
    let width = PRESETS.iter().map(|(n, _)| n.len()).max().unwrap_or(0);
    PRESETS
        .iter()
        .map(|(n, t)| format!("{n:<width$}  {}", summary(t)))
        .collect()
}

/// Prints the preset names with their summaries; it never reads the project or its config.
pub fn list() -> Result<i32> {
    for line in list_lines() {
        println!("{line}");
    }
    Ok(0)
}

/// Prints one preset; an unknown name is a usage error (exit 2) that names the available ones.
pub fn show(name: &str) -> Result<i32> {
    match PRESETS.iter().find(|(n, _)| *n == name) {
        Some((_, text)) => {
            print!("{text}");
            Ok(0)
        }
        None => {
            let names: Vec<&str> = PRESETS.iter().map(|(n, _)| *n).collect();
            eprintln!("unknown preset `{name}`; available: {}", names.join(", "));
            Ok(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PRESETS, summary};

    #[test]
    fn every_preset_has_a_title_and_summary() {
        for (name, text) in PRESETS {
            assert!(
                text.starts_with(&format!("# {name}\n\n> ")),
                "preset `{name}` must start with `# {name}`, a blank line and a `> ` summary"
            );
            assert!(!summary(text).is_empty(), "preset `{name}` has no summary");
        }
    }

    /// Fenced ```toml blocks of a Markdown text.
    fn toml_blocks(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur: Option<String> = None;
        for line in text.lines() {
            match (&mut cur, line.trim_end()) {
                (None, "```toml") => cur = Some(String::new()),
                (Some(_), "```") => out.extend(cur.take()),
                (Some(b), l) => {
                    b.push_str(l);
                    b.push('\n');
                }
                _ => {}
            }
        }
        out
    }

    #[test]
    fn every_toml_block_parses_as_a_brickie_config() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("brickie.toml");
        for (name, text) in PRESETS {
            for (i, block) in toml_blocks(text).iter().enumerate() {
                std::fs::write(&file, block).unwrap();
                if let Err(e) = brickie_check::config::load(&file) {
                    panic!("preset `{name}` toml block #{}: {e:#}\n{block}", i + 1);
                }
            }
        }
    }
}
