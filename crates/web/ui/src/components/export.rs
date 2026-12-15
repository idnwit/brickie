//! The standalone SVG export of the canvas (server-side only): every level, layout and
//! evaluation of the page in one XML document. Embedded as a Markdown image it is a static
//! picture; opened as a document its script pans, zooms and drills down client-side.

use super::canvas;
use crate::state::{Cx, Shared};
use brickie_web_api::{PageData, Params, level_index};
use sycamore::prelude::*;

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
    while let Some((at, needle)) = needles
        .iter()
        .filter_map(|n| rest.find(n).map(|i| (i, *n)))
        .min_by_key(|(i, _)| *i)
    {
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

/// Pan, zoom, reset, selection and drill-down for the standalone document. Every level is a
/// `g.lv` keyed by its path with its fitted transform in `data-t`; switching levels toggles
/// visibility and resets the viewport, with `?lv=` in the URL for Back/Forward. The script runs
/// only when the SVG is opened as a document, so the image embed stays a static picture.
const SCRIPT: &str = r#"
(function(){
var svg=document.documentElement,vp=document.getElementById('vp');
if(!svg||!vp){return}
var xh=document.querySelector('.xhint');if(xh){xh.style.display='none'}
var x=0,y=0,k=1,home={x:0,y:0,k:1},selected=null;
var lvs={},cur=null,gs=document.querySelectorAll('g.lv');
for(var i=0;i<gs.length;i++){
var g=gs[i];lvs[g.getAttribute('data-lv')]=g;
if(g.style.display!=='none'){cur=g}
}
function readVP(){x=0;y=0;k=1;var m=/translate\(([^,]+),([^\)]+)\) scale\(([^\)]+)\)/.exec(vp.getAttribute('transform')||'');if(m){x=parseFloat(m[1]);y=parseFloat(m[2]);k=parseFloat(m[3]);}home={x:x,y:y,k:k};}
function apply(){vp.setAttribute('transform','translate('+x+','+y+') scale('+k+')');}
readVP();
function box(){return {r:svg.getBoundingClientRect(),vb:svg.viewBox.baseVal};}
function point(e){var b=box();return {x:b.vb.x+(e.clientX-b.r.left)*b.vb.width/b.r.width,y:b.vb.y+(e.clientY-b.r.top)*b.vb.height/b.r.height};}
function zoomAt(px,py,factor){var nk=Math.max(0.15,Math.min(3,k*factor));x=px-(px-x)*(nk/k);y=py-(py-y)*(nk/k);k=nk;apply();}
function zoomEvent(e,factor){var p=point(e);zoomAt(p.x,p.y,factor);}
function closeItem(e){return e.target&&e.target.closest?e.target.closest('.node,.edge,.plink,.mcard,.zicon'):null;}
function levelURL(lv){var u=new URL(location.href);u.searchParams.delete('lv');u.searchParams.delete('brick');u.searchParams.delete('edge');u.searchParams.delete('item');if(lv&&lv!=='root'){u.searchParams.set('lv',lv)}return u.toString();}
function showLevel(lv,push){
var g=lvs[lv];
if(!g||g===cur){return}
if(cur){cur.style.display='none'}
g.style.display='';cur=g;
vp.setAttribute('transform',g.getAttribute('data-t')||'');
readVP();
selected=null;
if(push!==false){try{history.pushState({lv:lv},'',levelURL(lv))}catch(_){}}
}
function zoomTo(el){var lv=el&&el.getAttribute?el.getAttribute('data-lv'):null;if(lv&&lvs[lv]){showLevel(lv,true);return true}return false}
window.addEventListener('popstate',function(){var lv=new URLSearchParams(location.search).get('lv')||'root';showLevel(lv,false)});
var pan=null,moved=false;
svg.addEventListener('pointerdown',function(e){
if(e.button!==0||closeItem(e)){return}
pan={sx:e.clientX,sy:e.clientY,x:x,y:y};moved=false;
try{svg.setPointerCapture(e.pointerId)}catch(_){}
e.preventDefault();
});
svg.addEventListener('pointermove',function(e){
if(!pan){return}
var b=box(),sx=b.vb.width/b.r.width,sy=b.vb.height/b.r.height;
x=pan.x+(e.clientX-pan.sx)*sx;y=pan.y+(e.clientY-pan.sy)*sy;
if(Math.abs(e.clientX-pan.sx)+Math.abs(e.clientY-pan.sy)>3){moved=true}
apply();
});
svg.addEventListener('pointerup',function(){pan=null;setTimeout(function(){moved=false},0);});
svg.addEventListener('pointercancel',function(){pan=null;});
svg.addEventListener('wheel',function(e){e.preventDefault();zoomEvent(e,Math.exp(-e.deltaY*0.0015));},{passive:false});
svg.addEventListener('dblclick',function(e){
var n=e.target&&e.target.closest?e.target.closest('.node,.mcard'):null;
if(n&&zoomTo(n)){return}
if(!closeItem(e)){x=home.x;y=home.y;k=home.k;apply();}
});
svg.addEventListener('keydown',function(e){
var cx=(svg.viewBox.baseVal.x+svg.viewBox.baseVal.width/2),cy=(svg.viewBox.baseVal.y+svg.viewBox.baseVal.height/2),step=60;
if(e.key==='+'||e.key==='='){zoomAt(cx,cy,1.2);e.preventDefault();}
else if(e.key==='-'||e.key==='_'){zoomAt(cx,cy,1/1.2);e.preventDefault();}
else if(e.key==='0'){x=home.x;y=home.y;k=home.k;apply();e.preventDefault();}
else if(e.key==='ArrowLeft'){x+=step;e.preventDefault();}
else if(e.key==='ArrowRight'){x-=step;e.preventDefault();}
else if(e.key==='ArrowUp'){y+=step;e.preventDefault();}
else if(e.key==='ArrowDown'){y-=step;e.preventDefault();}
apply();
});
selected=svg.querySelector('.sel');
svg.addEventListener('click',function(e){
if(moved){return}
var zi=e.target&&e.target.closest?e.target.closest('.zicon'):null;
if(zi&&zoomTo(zi)){return}
var n=closeItem(e);
if(selected){selected.classList.remove('sel')}
selected=n;
if(selected){selected.classList.add('sel')}
});
var deep=new URLSearchParams(location.search).get('lv');
if(deep&&lvs[deep]){showLevel(deep,false)}
})();
"#;

/// The always-visible hint for image embeds: Markdown hosts show the SVG statically, so the
/// file itself says how to get the interactive document. The script hides it as soon as it
/// runs, so it only remains where scripts cannot run.
fn hint() -> &'static str {
    r#"<text class="xhint" x="1428" y="888" text-anchor="end">Open in new tab for interactive</text>"#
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
        "{}\n<style>{}</style>\n{}\n{}\n<script><![CDATA[{}]]></script>\n{}",
        shell_open(title, desc),
        crate::SVG_CSS,
        minify(body),
        hint(),
        SCRIPT,
        "</svg>\n"
    )
}

/// Render every level of `data` as one standalone, deterministic SVG document: the artifact
/// `brickie export` writes. Static as a Markdown image; opened as a document the embedded
/// script pans, zooms, selects and drills down with no server and no network.
#[cfg(not(target_arch = "wasm32"))]
pub fn render_svg(data: &PageData, params: &Params) -> String {
    let lv0 = level_index(&data.levels, params.level_path());
    let body = sycamore::render_to_string({
        let data = data.clone();
        let params = params.clone();
        move || {
            let paths: Vec<String> = data.levels.iter().map(|l| l.path.clone()).collect();
            let sh = Shared::new(data, params.clone());
            let defs = canvas::defs_view();
            let mut vp0 = String::new();
            let groups: Vec<View> = (0..paths.len())
                .map(|i| {
                    let cx = Cx::new(&sh, i, Some((SVG_W, SVG_H)));
                    let v = cx.view.get_clone_untracked();
                    let t = format!("translate({},{}) scale({})", v.x, v.y, v.k);
                    if i == lv0 {
                        vp0 = t.clone();
                    }
                    let hidden = if i == lv0 { "" } else { "display:none" };
                    let inner = canvas::inner(&cx);
                    let path = paths[i].clone();
                    view! {
                        g(class="lv", "data-lv"=path, "data-t"=t, style=hidden) {
                            (inner)
                        }
                    }
                })
                .collect();
            let groups = View::from(groups);
            view! {
                (defs)
                g(id="vp", transform=vp0) {
                    (groups)
                }
            }
        }
    });
    let body = clean(body, &data.cache.workspace);
    let path = &data.levels[lv0].path;
    let title = format!("brickie architecture canvas: {path}");
    let desc = "Static as a Markdown image. Opened directly it is interactive: drag the background to pan, use the wheel or +/- to zoom, arrow keys to pan and 0 or double-click the background to reset. Double-click a composite brick or click its magnifier to open it; the browser Back button returns. Brick and edge details are in their tooltips.";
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
