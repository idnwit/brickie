//! `brickie export`: write the canvas of one level as a standalone SVG file.

use super::args::ExportArgs;
use anyhow::{Context, Result};

const PRESETS: [&str; 4] = ["arch", "viol", "all", "custom"];
const BOUNDARIES: [&str; 2] = ["children", "frame"];

pub fn run(args: ExportArgs) -> Result<i32> {
    if let Some(preset) = &args.preset {
        anyhow::ensure!(
            PRESETS.contains(&preset.as_str()),
            "unknown preset `{preset}` (expected one of: {})",
            PRESETS.join(", ")
        );
    }
    if let Some(boundary) = &args.boundary {
        anyhow::ensure!(
            BOUNDARIES.contains(&boundary.as_str()),
            "unknown boundary mode `{boundary}` (expected one of: {})",
            BOUNDARIES.join(", ")
        );
    }
    if args.measure && brickie_check::check::needs_measure(&args.config) {
        let path = super::measure::measure(&args.config, None, None)?;
        eprintln!("brickie: wrote {}", path.display());
    }

    let options = brickie_web::SvgOptions {
        level: args.level.as_deref().map(level_path).unwrap_or_default(),
        preset: args.preset.clone().unwrap_or_default(),
        layers: args.layers.clone().unwrap_or_default(),
        boundary: args.boundary.clone().unwrap_or_default(),
    };

    let svg = brickie_web::graph_svg(&args.config, &options)
        .with_context(|| format!("export {}", args.out.display()))?;
    std::fs::write(&args.out, svg).with_context(|| format!("write {}", args.out.display()))?;
    eprintln!("brickie: wrote {}", args.out.display());
    Ok(0)
}

/// Accept `web`, `root/web` or `root` and store the level path the viewer uses.
fn level_path(level: &str) -> String {
    let parts: Vec<&str> = level
        .split('/')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        return String::new();
    }
    let joined = parts.join("/");
    if joined == "root" {
        "root".to_string()
    } else if joined.starts_with("root/") {
        joined
    } else {
        format!("root/{joined}")
    }
}

#[cfg(test)]
mod tests {
    use super::level_path;

    #[test]
    fn level_paths_match_the_viewer() {
        assert_eq!(level_path("root"), "root");
        assert_eq!(level_path("web"), "root/web");
        assert_eq!(level_path("root/web"), "root/web");
        assert_eq!(level_path(" web/api/ "), "root/web/api");
        assert_eq!(level_path("/"), "");
    }
}
