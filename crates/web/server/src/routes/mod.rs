//! HTTP routes: the page, the code viewer, the JSON endpoints, the design editor's
//! endpoints and the measure job (writes behind `guard`) and the wasm assets.

mod api;
mod assets;
mod docs;
mod editor;
mod events;
mod guard;
mod index;
mod interface;
mod measure;
mod svg;
mod view;

pub(crate) use assets::{bundle, wasm_embedded};

use super::AppState;
use crate::code::CodeProvider;
use axum::Router;
use axum::routing::{get, post};
use brickie_web_api::*;
use std::sync::Arc;

/// The full router: page, docs, code viewer (nested at `/code`), JSON endpoints, events, the
/// design editor and measure writes (behind the write guard) and the wasm assets.
pub fn router(state: AppState) -> Router {
    let code = codeview_host::router(Arc::new(CodeProvider::new(state.config())));
    Router::new()
        .nest_service(CODE_PATH.trim_end_matches('/'), code)
        .route(PAGE_PATH, get(index::index))
        .route(DOCS_PATH.trim_end_matches('/'), get(docs::root))
        .route(DOCS_PATH, get(docs::root))
        .route(&format!("{DOCS_PATH}{{*brick}}"), get(docs::brick))
        .route(README_PATH.trim_end_matches('/'), get(docs::readme_root))
        .route(README_PATH, get(docs::readme_root))
        .route(&format!("{README_PATH}{{*brick}}"), get(docs::readme_brick))
        .route(Diagnostics::PATH, get(api::diagnostics))
        .route(Functions::PATH, get(api::functions))
        .route(Graph::PATH, get(api::graph))
        .route(GRAPH_SVG_PATH, get(svg::graph_svg))
        .route(Interface::PATH, post(interface::interface))
        .route(EdgeUses::PATH, post(interface::edge_uses))
        .route(DesignGet::PATH, get(editor::state))
        .route(DesignEdit::PATH, post(editor::edit))
        .route(DesignMove::PATH, post(editor::move_brick))
        .route(DesignUndo::PATH, post(editor::undo))
        .route(DesignPublish::PATH, post(editor::publish))
        .route(DesignDiscard::PATH, post(editor::discard))
        .route(DesignLinks::PATH, post(editor::links))
        .route(DesignLinkCheck::PATH, post(editor::link_check))
        .route(DesignLevels::PATH, post(editor::levels))
        .route(DesignLayout::PATH, post(editor::layout))
        .route(DesignRelayout::PATH, post(editor::relayout))
        .route(MeasureStatus::PATH, get(measure::status))
        .route(EVENTS_PATH, get(events::events))
        .route(MeasureStart::PATH, post(measure::start))
        .route(&assets::ui_urls().0, get(assets::ui_js))
        .route(&assets::ui_urls().1, get(assets::ui_wasm))
        .with_state(state)
}
