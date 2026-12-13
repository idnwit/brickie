//! Standalone SVG export of the canvas.

use super::*;
use brickie_web_api::GRAPH_SVG_PATH;

#[tokio::test]
async fn svg_export_is_a_deterministic_standalone_canvas() {
    let s = Site::new();
    let (st, headers, svg) = s.get_full(GRAPH_SVG_PATH).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        headers["content-type"].to_str().unwrap(),
        "image/svg+xml; charset=utf-8"
    );
    assert_eq!(
        headers["x-content-type-options"].to_str().unwrap(),
        "nosniff"
    );
    assert!(
        headers["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("default-src 'none'")
    );
    assert!(
        headers["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("connect-src 'self'")
    );
    assert!(
        svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"),
        "{svg}"
    );
    for needle in [
        "<svg xmlns=\"http://www.w3.org/2000/svg\"",
        "viewBox=\"0 0 1440 900\"",
        "role=\"img\"",
        "id=\"xb-title\"",
        "<style>",
        ".node .box",
        ".edge .vis",
        ".pedge .line",
        "id=\"vp\"",
        "class=\"node",
        "class=\"sbadge",
        "class=\"heat h",
        "<script><![CDATA[",
        "pointerdown",
        "openLevel",
        "popstate",
        "Open in new tab for interactive",
    ] {
        assert!(svg.contains(needle), "missing {needle}: {svg}");
    }
    for absent in [
        "id=\"stage\"",
        "id=\"detail\"",
        "brickie-data",
        "class=\"ovl\"",
    ] {
        assert!(!svg.contains(absent), "unexpected {absent}: {svg}");
    }
    assert!(!svg.contains("data-hk"), "{svg}");
    assert!(svg.contains("score") && svg.contains("finding(s)"), "{svg}");
    assert!(svg.contains("code") && svg.contains("test lines"), "{svg}");
    assert_eq!(svg, s.get(GRAPH_SVG_PATH).await.1, "deterministic bytes");
}

#[tokio::test]
async fn svg_export_follows_view_params_and_rejects_design_mode() {
    let s = Site::new();
    let plain = s.get(GRAPH_SVG_PATH).await.1;
    let selected = s.get(&format!("{GRAPH_SVG_PATH}?brick=engine")).await.1;
    assert_ne!(plain, selected);
    assert!(
        selected.contains("node sel") || selected.contains("node  sel"),
        "{selected}"
    );
    let (st, _) = s.get(&format!("{GRAPH_SVG_PATH}?edit=1")).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn svg_export_escapes_workspace_text() {
    let s = Site::new();
    let config = std::fs::read_to_string(s.config()).unwrap().replace(
        "members = [\"eng\"]",
        "members = [\"eng\"]\ndesc = \"bad <script>alert(1)</script> & \\\"quoted\\\"\"",
    );
    std::fs::write(s.config(), config).unwrap();
    let (st, svg) = s.get(GRAPH_SVG_PATH).await;
    assert_eq!(st, StatusCode::OK);
    assert!(!svg.contains("<script>alert(1)</script>"), "{svg}");
    assert!(
        svg.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "{svg}"
    );
}

#[test]
fn graph_svg_helper_exports_without_the_server() {
    let s = Site::new();
    let svg = crate::graph_svg(&s.config(), &crate::SvgOptions::default()).unwrap();
    assert!(svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(svg.contains("class=\"node"), "{svg}");
    assert!(!svg.contains("<script"), "{svg}");
    let bad = crate::SvgOptions {
        level: "root/nope".into(),
        ..Default::default()
    };
    let err = crate::graph_svg(&s.config(), &bad).unwrap_err();
    assert!(
        err.to_string().contains("unknown level `root/nope`"),
        "{err}"
    );
}
