//! The HTTP JSON endpoints. One marker type per endpoint implements [`Endpoint`]; the server
//! mounts it at `E::PATH` with handlers typed by [`ReqOf`] and [`ResOf`], and the UI calls the
//! same `E::PATH` and decodes the same `E::Res`.
//!
//! `Req` is the input: the JSON body of a POST endpoint, or the query string of a GET endpoint
//! (the viewer [`Params`]). With `edit=1` the GET endpoints answer for the working tree (the draft
//! when one exists, else the published design), marked for the editor. `()` means the endpoint
//! takes no input.

mod editor;
mod measure;

pub use editor::*;
pub use measure::*;

use crate::{
    DiagView, EdgeItemView, EdgeUsesRequest, FnRow, InterfaceRequest, InterfaceView, LevelView,
    Params,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// A JSON endpoint: its path and its request and response types. Implemented by one marker
/// type per endpoint; the server and the viewer both read the three from here.
pub trait Endpoint {
    /// The URL path the server mounts it at.
    const PATH: &'static str;
    /// The input: a JSON body (POST) or the query string (GET); `()` for none.
    type Req: Serialize + DeserializeOwned;
    type Res: Serialize + DeserializeOwned;
}

/// The request type of endpoint `E`.
pub type ReqOf<E> = <E as Endpoint>::Req;
/// The response type of endpoint `E`.
pub type ResOf<E> = <E as Endpoint>::Res;

/// `GET /api/graph?<params>`: every level of the brick tree (marked for the editor with
/// `edit=1`).
pub struct Graph;
impl Endpoint for Graph {
    const PATH: &'static str = "/api/graph";
    type Req = Params;
    type Res = Vec<LevelView>;
}

/// `GET /api/diagnostics?<params>`: the findings visible under `params`.
pub struct Diagnostics;
impl Endpoint for Diagnostics {
    const PATH: &'static str = "/api/diagnostics";
    type Req = Params;
    type Res = Vec<DiagView>;
}

/// `GET /api/functions?<params>`: the function rows matching `params`.
pub struct Functions;
impl Endpoint for Functions {
    const PATH: &'static str = "/api/functions";
    type Req = Params;
    type Res = Vec<FnRow>;
}

/// `POST /api/interface`: the declared interface of a brick, with uses.
pub struct Interface;
impl Endpoint for Interface {
    const PATH: &'static str = "/api/interface";
    type Req = InterfaceRequest;
    type Res = InterfaceView;
}

/// `POST /api/edge-uses`: every reference site from one brick into another, by used item.
pub struct EdgeUses;
impl Endpoint for EdgeUses {
    const PATH: &'static str = "/api/edge-uses";
    type Req = EdgeUsesRequest;
    type Res = Vec<EdgeItemView>;
}

/// `GET /api/graph.svg?<params>`: the current level's canvas as a standalone SVG.
pub const GRAPH_SVG_PATH: &str = "/api/graph.svg";

/// `GET /`: the page (HTML, query = [`Params`]).
pub const PAGE_PATH: &str = "/";
/// `GET /code/?path=&line=&col=`: the code viewer (`codeview`), embedded by the source popup
/// and the target of every source link (it needs JavaScript).
pub const CODE_PATH: &str = "/code/";
/// `GET /docs/<brick path>`: a brick's documentation page (HTML, no JavaScript); `/docs/` is
/// the root (the top bricks).
pub const DOCS_PATH: &str = "/docs/";
/// `GET /readme/<brick path>`: a brick's rendered `README.md` page (HTML); `/readme/` is the root.
pub const README_PATH: &str = "/readme/";
