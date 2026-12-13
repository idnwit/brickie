//! Edge and finding details.

use super::super::card::card_view;
use super::links::*;
use crate::components::links::end;
use crate::state::*;
use brickie_web_api::{EdgeView, LevelLink};
use sycamore::prelude::*;

/// The `[[link]]`s of the level that cover edge `x`: same ends, and a kind and scope it
/// covers. Approximation of the server's `covering_link`: an edge aggregated over prod and
/// test refs only matches the prod-or-all scope, and a `composite/child` link matches every
/// entry into the composite (the edge does not record which child it enters through).
fn backing_links<'a>(cx: &'a Cx, x: &EdgeView) -> Vec<&'a LevelLink> {
    cx.level()
        .links
        .iter()
        .filter(|e| {
            !e.planned
                && end(cx, &e.from) == Some(x.from)
                && end(cx, &e.to) == Some(x.to)
                && (e.kinds.is_empty() || e.kinds.contains(&x.kind))
                && (e.scope == "all" || e.scope == if x.test { "test" } else { "prod" })
        })
        .collect()
}

pub(super) fn edge_detail(cx: &Cx, e: usize) -> View {
    let g = &cx.m.g;
    let x = g.edges[e].clone();
    let finds: Vec<View> = x
        .diags
        .iter()
        .cloned()
        .map(|id| {
            let href = cx.params.get_clone().with(|p| p.item = id.clone()).url();
            let (c, id2) = (cx.clone(), id.clone());
            view! { div { a(href=href, class="mono", on:click=move |ev: Click| {
                ev.prevent_default();
                c.go(c.params.get_clone().with(|p| p.item = id2.clone()));
            }) { (id) } } }
        })
        .collect();
    let finds = View::from(finds);
    let scope = if x.test { "test scope only" } else { "prod" };
    let end = |b: usize| {
        if x.frame() && !g.bricks[b].ghost {
            let n = format!("{} (frame)", cx.level().name());
            view! { span { (n) } }
        } else {
            brick_link(cx, b)
        }
    };
    // Brick paths of the ends; the frame end is the current level's composite.
    let path = |b: usize| {
        if x.frame() && !g.bricks[b].ghost {
            cx.level().path.clone()
        } else {
            g.bricks[b].path.clone()
        }
    };
    let sites = super::iface::edge_section(cx, path(x.from), path(x.to), x.kind.clone());
    let mut reasons: Vec<&str> = Vec::new();
    for e in backing_links(cx, &x) {
        if !reasons.contains(&e.reason.as_str()) {
            reasons.push(&e.reason);
        }
    }
    let links = (!reasons.is_empty()).then(|| {
        let rows: Vec<View> = reasons
            .iter()
            .map(|r| {
                let t = r.to_string();
                view! { p(class="link-note") { (t) } }
            })
            .collect();
        let rows = View::from(rows);
        view! {
            h4(title="The [[link]] declarations of this level that cover this edge") { "Links" }
            (rows)
        }
    });
    let (from, to, kind) = (end(x.from), end(x.to), x.kind.clone());
    let title = format!("Deps findings ({})", x.diags.len());
    view! {
        h2 { (from) " " span(class="muted") { (kind) } " \u{2192} " (to) }
        div { span(class="tag") { (scope) } }
        h4 { (title) }
        (finds)
        (links)
        (sites)
    }
}

pub(super) fn finding_detail(cx: &Cx, i: usize) -> View {
    let d = cx.m.diags[i].clone();
    let bricks: Vec<View> = d
        .bricks
        .iter()
        .filter_map(|n| cx.brick(n))
        .map(|b| {
            let l = brick_link(cx, b);
            view! { span { (l) " " } }
        })
        .collect();
    let bricks = View::from(bricks);
    let c = cx.clone();
    let clear = view! { a(href="#", on:click=move |e: Click| { e.prevent_default(); c.go(c.params.get_clone().with(|p| p.item.clear())); }) { "\u{2190} back" } };
    let card_v = card_view(d, cx.modal);
    view! {
        div(class="sh") { (clear) }
        p { "Bricks: " (bricks) }
        (card_v)
    }
}
