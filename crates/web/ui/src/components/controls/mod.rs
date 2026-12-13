//! The header: level breadcrumb, presets, data layers, fit/reload, measure, side-panel
//! toggles and the finding counts.

mod boundary;
mod crumbs;
mod measure;
mod panes;

pub use boundary::boundary;
pub use crumbs::crumbs;
pub use panes::toggle_pane;
mod presets;
mod toggles;

use crate::platform;
use crate::state::*;
use brickie_web_api::GRAPH_SVG_PATH;
use presets::{presets, vscope};
use sycamore::prelude::*;
use toggles::layers_menu;

/// Findings among the layers that are on.
fn counts(cx: &Cx) -> impl Fn() -> View + 'static {
    let cx = cx.clone();
    move || {
        let shown = cx.eval.with(|ev| ev.von.iter().filter(|v| **v).count());
        let total = cx.m.diags.len();
        let hidden = if shown < total {
            format!(" \u{00B7} {} hidden by layers", total - shown)
        } else {
            String::new()
        };
        let tip = format!(
            "Findings of the data layers that are on ({shown} of {total}). Brick badges count all layers."
        );
        view! {
            span(title=tip) { b(class="err") { (shown.to_string()) } (if shown == 1 { " error" } else { " errors" }) (hidden) }
        }
    }
}

/// Link to the standalone SVG of the current view (hidden in Design mode, which the export
/// rejects: an export is a review artifact, not editor chrome).
fn export_link(cx: &Cx) -> impl Fn() -> View + 'static {
    let cx = cx.clone();
    move || {
        if cx.editing() {
            return View::default();
        }
        let q = cx.params.with(|p| p.query());
        let href = if q.is_empty() {
            GRAPH_SVG_PATH.to_string()
        } else {
            format!("{GRAPH_SVG_PATH}?{q}")
        };
        view! {
            a(class="segb sm", href=href, target="_blank", title="Open the canvas as a standalone SVG (interactive when opened directly; static when embedded in Markdown)") { "SVG" }
        }
    }
}

pub fn header(cx: &Cx) -> View {
    let (vscope, menu) = (vscope(cx), layers_menu(cx));
    let c = cx.clone();
    let fit = move |_: Click| {
        if let Some(s) = c.stage.get() {
            c.view.set(c.fit(s));
        }
    };
    // Bricks stay where they are dragged; this puts them back where the layout placed them (in
    // edit mode also forgetting the level's stored positions).
    let c = cx.clone();
    let relayout = move |_: Click| {
        if c.editing() {
            return crate::components::editor::relayout(&c);
        }
        c.drag.set(Default::default());
        if let Some(s) = c.stage.get() {
            c.view.set(c.fit(s));
        }
    };
    let design = crate::components::editor::design_button(cx);
    let counts = View::from(counts(cx));
    let measure = measure::measure(&cx.m.cache, cx.bus.job);
    let pill = measure::pill(cx.bus.pill);
    let presets = presets(cx);
    let panes = panes::pane_buttons(cx);
    let export = export_link(cx);
    view! {
        header {
            b { "brickie" }
            (presets)
            (vscope)
            (menu)
            button(id="fit", title="Fit the graph in the stage", on:click=fit) { "Fit" }
            button(id="relayout", title="Lay the level out again: moved bricks go back where the automatic layout places them", on:click=relayout) { "Auto layout" }
            button(id="reload", on:click=move |_: Click| platform::reload()) { "Reload" }
            (export)
            (design)
            (measure)
            (pill)
            span(class="cnt") { (counts) }
            (panes)
        }
    }
}
