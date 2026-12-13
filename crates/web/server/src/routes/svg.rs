//! `GET /api/graph.svg`: the canvas of one level as a standalone SVG document.

use super::view;
use crate::{AppState, Failure};
use axum::extract::{Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use brickie_web_api::Params;

pub async fn graph_svg(
    State(st): State<AppState>,
    Query(p): Query<Params>,
) -> Result<Response, Failure> {
    if p.editing() {
        return Err(Failure(
            StatusCode::BAD_REQUEST,
            "SVG export is a view-mode artifact: remove edit=1".into(),
        ));
    }
    let data = view::page(&st, &p)?;
    let mut res = brickie_ui::render_svg(&data, &p).into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("image/svg+xml; charset=utf-8"),
    );
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        header::HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::CONTENT_SECURITY_POLICY,
        header::HeaderValue::from_static(
            "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'",
        ),
    );
    Ok(res)
}
