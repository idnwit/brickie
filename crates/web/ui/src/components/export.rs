//! The standalone static SVG export of the canvas (server-side only): the same level, layout
//! and evaluation as the page, wrapped as a scriptless XML document for Markdown embeds.

use super::canvas;
use crate::state::{Cx, Shared};
use brickie_web_api::{PageData, Params, level_index};

/// Virtual stage width of the export viewport (SVG user units).
pub const SVG_W: f64 = 1440.0;
/// Virtual stage height of the export viewport (SVG user units).
pub const SVG_H: f64 = 900.0;

/// Remove Sycamore's hydration marker comments (`<!--t-->`, `<!-->`, `<!--/-->`): inert in
/// HTML but not all XML-valid in a standalone SVG document.
fn strip_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find("<!--") {
        out.push_str(&rest[..at]);
        if rest[at..].starts_with("<!-->") {
            rest = &rest[at + 5..];
            continue;
        }
        let after = &rest[at + 4..];
        match after.find("-->") {
            Some(end) => rest = &after[end + 3..],
            None => {
                out.push_str(&rest[at..]);
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Remove SSR hydration keys inside tags. Text nodes are left alone: `<` there is already
/// escaped, so a tag boundary scan cannot confuse user text for markup.
fn strip_hk_attrs(s: &str) -> String {
    const MARK: &str = " data-hk=\"";
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(lt) = rest.find('<') {
        let Some(gt) = rest[lt..].find('>').map(|i| lt + i) else {
            out.push_str(rest);
            return out;
        };
        out.push_str(&rest[..lt]);
        let mut tag = rest[lt..=gt].to_string();
        while let Some(at) = tag.find(MARK) {
            let value = at + MARK.len();
            let Some(end) = tag[value..].find('"').map(|i| value + i) else {
                break;
            };
            tag.replace_range(at..=end, "");
        }
        out.push_str(&tag);
        rest = &rest[gt + 1..];
    }
    out.push_str(rest);
    out
}

/// Show workspace paths in tooltips relative to the measured root, never as a machine-local
/// absolute path in a shareable artifact.
fn workspace_relative(s: &str, workspace: &str) -> String {
    let root = workspace.trim_end_matches('/');
    if root.is_empty() || root == "/" {
        return s.to_string();
    }
    let raw = format!("{root}/");
    let escaped = xml(&raw);
    let needles: Vec<&str> = if raw == escaped {
        vec![raw.as_str()]
    } else {
        vec![raw.as_str(), escaped.as_str()]
    };
    strip_root(s, &needles)
}

/// Drops each `root/` needle, but only at a path boundary: a nested directory that merely
/// contains the root's tail (`src/repo/x` for root `/repo`) is not an absolute path.
fn strip_root(s: &str, needles: &[&str]) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    loop {
        let Some((at, needle)) = needles
            .iter()
            .filter_map(|n| rest.find(n).map(|i| (i, *n)))
            .min_by_key(|(i, _)| *i)
        else {
            break;
        };
        out.push_str(&rest[..at]);
        let boundary = rest[..at].bytes().next_back().is_none_or(|b| {
            !b.is_ascii_alphanumeric() && !matches!(b, b'/' | b'.' | b'-' | b'_' | b'~')
        });
        if boundary {
            rest = &rest[at + needle.len()..];
        } else {
            out.push_str(needle);
            rest = &rest[at + needle.len()..];
        }
    }
    out.push_str(rest);
    out
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn clean(body: String, workspace: &str) -> String {
    workspace_relative(&strip_hk_attrs(&strip_comments(&body)), workspace)
}

fn shell_open(title: &str, desc: &str) -> String {
    let (w, h) = (SVG_W as u32, SVG_H as u32);
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            "\n",
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}""#,
            r#" preserveAspectRatio="xMidYMid meet" role="img" aria-labelledby="xb-title xb-desc" tabindex="0">"#,
            "\n",
            r#"<title id="xb-title">{title}</title>"#,
            "\n",
            r#"<desc id="xb-desc">{desc}</desc>"#,
            "\n",
            r#"<rect class="xbg" x="0" y="0" width="{w}" height="{h}"/>"#,
        ),
        w = w,
        h = h,
        title = xml(title),
        desc = xml(desc),
    )
}

/// Shrinks the exported markup without changing what it draws: drops attributes the standalone
/// document never reads, moves the common `text-anchor` into CSS, and rounds long float tails.
fn minify(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        match rest[lt..].find('>') {
            Some(e) => {
                out.push_str(&clean_tag(&rest[lt..=lt + e]));
                rest = &rest[lt + e + 1..];
            }
            None => {
                out.push_str(&rest[lt..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Rounds every float with three or more decimals inside a tag to two, e.g. path data and
/// transforms. Text content is never touched because only `<...>` spans reach this.
fn round_floats(tag: &str) -> String {
    let b = tag.as_bytes();
    let mut out = String::with_capacity(tag.len());
    let mut i = 0;
    while i < b.len() {
        if is_num_start(b, i) {
            let (num, next) = take_number(tag, i);
            out.push_str(&round_number(num));
            i = next;
        } else {
            let n = utf8_len(b[i]);
            out.push_str(&tag[i..i + n]);
            i += n;
        }
    }
    out
}

fn is_num_start(b: &[u8], i: usize) -> bool {
    b[i].is_ascii_digit() || (b[i] == b'-' && b.get(i + 1).is_some_and(u8::is_ascii_digit))
}

/// Returns the number starting at `start` (`-?digits[.digits]`) and the index after it.
fn take_number(tag: &str, start: usize) -> (&str, usize) {
    let b = tag.as_bytes();
    let mut i = start + usize::from(b[start] == b'-');
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    (&tag[start..i], i)
}

fn round_number(num: &str) -> String {
    let Some(dot) = num.find('.') else {
        return num.to_string();
    };
    if num.len() - dot - 1 < 3 {
        return num.to_string();
    }
    let v: f64 = num.parse().unwrap_or(0.0);
    let mut s = format!("{v:.2}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" { "0".into() } else { s }
}

fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else {
        4
    }
}

fn clean_tag(tag: &str) -> String {
    let mut t = round_floats(tag);
    for name in [
        "data-id",
        "data-lv",
        "tabindex",
        "text-anchor",
        "stroke-linecap",
        "marker-start",
        "stroke-dasharray",
    ] {
        t = strip_named_attr(&t, name);
    }
    t
}

/// Removes ` name="..."` only when the attribute carries no information for the standalone
/// document: `data-id`, `tabindex`, empty `data-lv`, `text-anchor="middle"` (CSS covers it),
/// `stroke-linecap="butt"` (the initial value), and empty `marker-start`/`stroke-dasharray`.
fn strip_named_attr(tag: &str, name: &str) -> String {
    let pat = format!(" {name}=\"");
    let Some(i) = tag.find(&pat) else {
        return tag.to_string();
    };
    let Some(j) = tag[i + pat.len()..].find('"') else {
        return tag.to_string();
    };
    let value = &tag[i + pat.len()..i + pat.len() + j];
    let drop = match name {
        "text-anchor" => value == "middle",
        "stroke-linecap" => value == "butt",
        "data-lv" | "marker-start" | "stroke-dasharray" => value.is_empty(),
        _ => true,
    };
    if drop {
        format!("{}{}", &tag[..i], &tag[i + pat.len() + j + 1..])
    } else {
        tag.to_string()
    }
}

fn document(title: &str, desc: &str, body: &str) -> String {
    format!(
        "{}\n<style>{}</style>\n{}\n{}",
        shell_open(title, desc),
        crate::SVG_CSS,
        minify(body),
        "</svg>\n"
    )
}

/// Render the canvas of `params` as a standalone, deterministic, scriptless SVG document:
/// the artifact `brickie export` writes, meant to be committed and embedded as a static
/// Markdown image.
#[cfg(not(target_arch = "wasm32"))]
pub fn render_svg_static(data: &PageData, params: &Params) -> String {
    let body = sycamore::render_to_string({
        let data = data.clone();
        let params = params.clone();
        move || {
            let sh = Shared::new(data, params.clone());
            let lv = sh.level_of(&params);
            let cx = Cx::new(&sh, lv, Some((SVG_W, SVG_H)));
            canvas::content(&cx)
        }
    });
    let body = clean(body, &data.cache.workspace);
    let lv = level_index(&data.levels, params.level_path());
    let path = &data.levels[lv].path;
    let title = format!("brickie architecture canvas: {path}");
    let desc =
        "Static architecture canvas for documentation; `brickie serve` shows the interactive view.";
    document(&title, desc, &body)
}

#[cfg(test)]
mod tests {
    use super::{minify, strip_comments, strip_hk_attrs, workspace_relative};

    #[test]
    fn hydration_comments_are_removed() {
        assert_eq!(
            strip_comments("<a><!--t-->x<!--><!--/-->y<!---->z</a>"),
            "<a>xyz</a>"
        );
        assert_eq!(
            strip_hk_attrs(r#"<a data-hk="0.1"> data-hk="text" <b data-hk="0.2"/></a>"#),
            r#"<a> data-hk="text" <b/></a>"#
        );
        assert_eq!(
            workspace_relative("/repo/a.rs:/repo/b.rs", "/repo"),
            "a.rs:b.rs"
        );
        assert_eq!(
            workspace_relative("/repo/src/repo/x.rs", "/repo"),
            "src/repo/x.rs"
        );
    }

    #[test]
    fn minify_drops_dead_attributes_and_rounds_floats() {
        let tag = r#"<g class="node" data-id="x" tabindex="0" data-lv="" data-lv="root/a" text-anchor="middle" stroke-linecap="butt" marker-start="" transform="translate(1.234567,2.0)"><title>a &gt; b 1.2345</title></g>"#;
        let out = minify(tag);
        assert!(!out.contains("data-id"), "{out}");
        assert!(!out.contains("tabindex"), "{out}");
        assert!(out.contains("data-lv=\"root/a\""), "{out}");
        assert!(!out.contains("text-anchor"), "{out}");
        assert!(!out.contains("stroke-linecap"), "{out}");
        assert!(out.contains("translate(1.23,2.0)"), "{out}");
        assert!(out.contains("a &gt; b 1.2345"), "{out}");
    }
}
