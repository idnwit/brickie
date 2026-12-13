# Serve

Scope: `brickie serve` webview, its decisions, the layout port, the embedded code viewer. Back to [../design.md](../design.md).

`brickie serve`: axum + sycamore, no htmx, no JS framework. It reads cache and configs like
`check` and shows the same `Diagnostic` values; every file:line span opens the code viewer.

| Decision | Reason |
| --- | --- |
| `crates/web/api` holds a typed `Endpoint` trait and every type crossing the port | a contract change fails to compile on both sides |
| One component tree, rendered on the server (SSR with hydration keys) and hydrated in wasm | the no-JS page is complete but read-only |
| Page JSON holds all diagnostics, levels and functions; nothing is filtered on the server | filters and presets are client-only |
| Layout runs once per level from the full edge set; presets and selection only change styles | no relayout, no flicker. The layout is not cached |
| View state lives in the URL query (`Params`), links keep real `href`s | back/forward and shared links render the same view |
| Selection is single: nothing, one brick or one link (no multi-select, tag-row or box selection). A link scopes the findings list to its own findings and hides the Functions table; a brick scopes both to itself | one rule per list, no union of scopes to explain |
| All writing endpoints pass one guard: loopback bind, loopback `Host`, same `Origin` | CSRF and DNS rebinding |
| Change detection by an mtime watcher feeding SSE (`/api/events`), not the `notify` crate | no new dependency, no inotify limits, same on every filesystem |
| New SSE connections get current state first | `EventSource` reconnect resyncs without replay |
| Measure job runs in the server process, single flight (`/api/measure`) | one cache writer; the page shows progress |
| Colours are CSS variables in `crates/web/ui/styles/`; classes change style, never geometry | state changes never move layout |
| Canvas SVG export (`/api/graph.svg`, `brickie export`) reuses the SSR canvas for a standalone artifact of one level; `edit=1` is rejected | the document artifact and the page share layout, evaluation and metric rendering instead of a second graph implementation |
| SVG interactivity is progressive: a fixed pan/zoom script runs when the file is opened directly, while Markdown image and `<img>` contexts show the same file statically | browsers disable scripts and hit-testing for SVG used as an image; claiming interactivity inside Markdown would be false |

- Endpoint list: `crates/web/api`. Bundle: built by `crates/web/server/build.rs` (feature `ui`)
  into `OUT_DIR` and embedded; without the feature or toolchain it serves the read-only SSR page
  (cargo warning).
- **Brick score** (`crates/web/api/src/model/score.rs`, the only place): `errors + sum over
  functions of max(0, worst ratio - 1)`, whatever layers are shown.
- **Layers and presets**: Architecture = edges plus `deps` findings; Violations = error findings
  only; All; Custom. Finding groups: `deps`, `cx`, `stale`, `interface`.
- sycamore 0.9: `view!` treats any non-identifier expression as dynamic, so bind values to
  locals first. Element handlers need `web_sys` event types even on the server target.
- Zoom and level views: [levels.md](levels.md). Design mode: [editor.md](editor.md).

## SVG export

`GET /api/graph.svg?<params>` and `brickie export <out.svg>` render the canvas of one level as a
self-contained SVG document. The CLI takes `--level` (`web` or `root/web`), `--preset`, `--layers`,
`--boundary` and `--measure`; `brickie_web::graph_svg` loads the same working design and cache
without starting the server. Both paths use the same `PageData`, `Params`, layout and evaluation as
the page, then strip hydration-only markup, dead attributes and float tails, and show workspace
paths relative to the measured root. The file has no header, panels, breadcrumbs or editor overlay;
planned links stay because they are canvas content. `lv`, preset/layer, selection, focus and
boundary params affect the output; function table params do not. Design mode is not exportable
(`edit=1` answers 400): the artifact is for review, not for editing.

The SVG carries the same visible brick metrics as the canvas (finding badge, heat bar, tag and
code/test line summary) plus the same `<title>` details (score, complexity excess, children, edge
counts and link reasons). The two artifacts differ in script: `brickie export` writes the smallest
variant — one level, no script, no hint — meant to be committed and embedded as a Markdown image;
the served endpoint keeps the interactive script (pan, wheel/keyboard zoom, reset, selection) plus
an `Open in new tab for interactive` hint that the script hides as soon as it runs, so the hint
only remains where scripts cannot run. On the endpoint the `data-lv` hooks let the magnifier or a
double-click on a composite fetch that level's `/api/graph.svg` and swap `#vp` in place
(SPA-style, with `history.pushState` for Back); a downloaded `file://` document or a failed fetch
falls back to a full navigation. In an
image embed such as `<img src="architecture.svg">` on GitHub/GitLab/VS Code the platform shows a
static image; that is a deliberate degradation, not a feature claim.

## Layout port

`crates/lib/algo/layout` is a function-by-function port of the Python prototype viewer's
JavaScript. Deviations: rows are tags, no areas, side columns or families; exact-integer LCG in
the annealer; one layout candidate; routes are cubic segments. Data remap: layers -> tags; edge
kinds -> `uses`, `implements`, `reexports`; statuses -> `ok`, violating.

| Decision | Reason |
| --- | --- |
| The planned link pairs (valid links with no measured edge, served per level with `filter`) are layout edges in every mode (after the graph edges) and drawn on their routes, one line per pair | lanes and bricks are ordered for the links too; link lines leave from side ports and go around boxes instead of cutting through them |
| The untagged lane goes where the edges' summed lane span is least (last on ties), inside the inbound/outbound lanes | it has no tag order to keep; in the middle it blocks the lanes it does not link |
| A row gap that no edge crosses is `GAPY_FREE` (36), not `GAPY` (72) | an empty gap needs room for the interface labels only |
| Link marks ("!", "?", "A") and the hover reason label take the route point nearest the middle clear of boxes and other marks | marks where edges cross piled up on each other and on brick text |

## Code viewer

`/code/`: a generic read-only code browser (explorer, Monaco, marks, go to definition and
references). It knows nothing about bricks, rules or the cache.

- It is the composite `crates/lib/codeview` (tag `lib`, beside `algo`): `port` (contract: serde
  only, wasm-safe, `Provider` trait, endpoints, `postMessage` messages), `app` (wasm UI), `host`
  (axum router, embeds the `app` bundle as a file). `app` and `host` use only `port`.
  `web -> codeview` is allowed, `codeview -> *` denied.
- `crates/web/server/src/code/` implements `Provider` from config, cache and check result.
- The UI opens it in an iframe: `/code/?path=&line=&col=`. Marks are finding spans. Bands are
  one bar per function plus one per decision-tree node, heat = value / limit.
- `crates/lib/codeview/host/build.rs` (feature `ui`) builds the app and fetches monaco-editor from
  npm (hash checked, cached under `target/`). No CDN at runtime.

| Decision | Reason |
| --- | --- |
| iframe, not an inline component | keeps Monaco (3-5 MB) out of the UI bundle and its hydration |
| The port is the only contract | either side changes alone; `/code/` also runs standalone |
| `ToHost::Ready` message | messages sent on iframe `load` arrived before wasm started |
| Monaco fetched, not vendored | repo stays small |
| `POST` + JSON, paths checked by `valid_path` | no path escapes the workspace |

Open: hover (a `Hover` type, an endpoint, a `Provider` method).

## Brick docs

`/docs/<brick path>` (`/docs/` lists the top bricks): a docs.rs-style page per brick, plain SSR
HTML with no JavaScript. The brick details panel links to it.

| Decision | Reason |
| --- | --- |
| Items are the brick's declared interface (`brickie_check::interface`); a composite shows its children and its exported children's items | one decision of what a brick declares, shared with `check` and `brickie interface` |
| The cache keeps the whole doc comment (`Item.doc`, markdown); listings show `doc_summary` (first paragraph) | the docs page needs the full text; one stored form, the summary is derived |
| The header shows the config `desc` as a subtitle, then the inner doc (`//!`) of the brick's root module (`Module.doc`, from the SCIP module symbol at measure time): the one module whose parent is outside the brick, else its one library crate root; none for a composite of several crates | docs.rs-style crate docs; only `measure` reads code, and rust-analyzer already documents module symbols |
| Markdown via `pulldown-cmark`; raw HTML in doc comments is shown as text | doc comments must not inject markup into the page |
| Each item shows up to 3 use sites per using brick, with the source line | real usage is what docs.rs cannot show |
| Associated items (`Type::name`) render under their type; ones whose type is not on the page go to "Associated items" | rustdoc-like grouping from the data the cache has |
| View structs live in `brickie-web-api` (`DocsPage`), built in `data`, rendered in `render` | keeps the server's `routes -> render/data` layering |

Gaps: no intra-doc link resolution, no trait impls or fields/variants (not cached), no search.
