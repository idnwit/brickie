# brickie

[![CI](https://github.com/idnwit/brickie/actions/workflows/ci.yml/badge.svg)](https://github.com/idnwit/brickie/actions/workflows/ci.yml)
[![dev release](https://github.com/idnwit/brickie/actions/workflows/dev-release.yml/badge.svg)](https://github.com/idnwit/brickie/actions/workflows/dev-release.yml)
[![release](https://github.com/idnwit/brickie/actions/workflows/release-binaries.yml/badge.svg)](https://github.com/idnwit/brickie/releases/latest)

Check a Rust workspace against architecture rules you write yourself, and review what coding agents changed.

[![The brickie viewer: bricks, dependency edges and function complexity](docs/screenshots/overview.png)](docs/webui.md)

## What it does

1. **Measure**: finds the dependencies between modules and the complexity of every function.
2. **Check**: compares the results with the rules and links in `brickie.toml` and fails CI on violations.
3. **View**: a local web page shows bricks, dependencies and findings next to the source.

You group crates and modules into *bricks* and say which bricks may depend on which. brickie has no
built-in architecture: the rules are yours. Coding agents read `brickie llms.txt` to learn the workflow.

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/idnwit/brickie/main/install.sh | sh
```

Linux x86_64 and macOS. `brickie measure` also needs `rust-analyzer` on `PATH`. Other options and
building from source: [docs/usage.md](docs/usage.md).

## Quick start

Create `brickie.toml` in the workspace root:

```toml
[[brick]]
name = "engine"
members = ["acme-engine"]    # a package, module prefix or path

[[brick]]
name = "app"
members = ["acme-app"]

[[rule]]                     # a principle: what the design allows (nothing else is)
from = "app"
to = "engine"
reason = "the app drives the engine"

[[link]]                     # a declared dependency; valid only if a rule allows it
from = "app"
to = "engine"
reason = "main calls the engine"

[[complexity]]
bricks = "*"
cognitive = 15               # a function above this fails
```

Then:

```sh
brickie measure   # slow, once per code change: runs rust-analyzer
brickie check     # fast: exits 1 on errors
brickie check --measure --format short   # the gate for hooks and agents: re-measures when stale
brickie serve     # viewer on http://127.0.0.1:7881
```

Rules and links default to `scope = "all"`; narrow with `scope = "prod"` or `"test"`. A code edge is allowed only when a link covers it and a rule allows that link (`deps/unlinked` otherwise).
`check` verifies structure, not runtime behaviour: keep the project's own tests.

## Architecture

brickie's own workspace, exported with `brickie export docs/architecture.svg`. Click the image
(or [open full-page](https://cdn.jsdelivr.net/gh/idnwit/brickie@main/docs/architecture.svg)) for
the interactive document — pan, zoom, drill down into bricks and hover the tooltips;
`brickie serve` shows the live viewer:

[![brickie architecture](docs/architecture.svg)](https://cdn.jsdelivr.net/gh/idnwit/brickie@main/docs/architecture.svg)

## Docs

| Topic | Where |
| --- | --- |
| Install, commands, CI, building the viewer | [docs/usage.md](docs/usage.md) |
| Full config reference and diagnostic codes | [docs/llms.txt](docs/llms.txt), [example](docs/examples/brickie.toml) |
| What each metric means, with examples | [docs/metrics](docs/metrics/README.md) |
| The web viewer | [docs/webui.md](docs/webui.md) |
| Architecture presets (`brickie preset`) | [docs/presets](docs/presets/) |
| Design | [docs/design.md](docs/design.md) |
| Contributing and releases | [CONTRIBUTING.md](CONTRIBUTING.md) |

## License

[MIT](LICENSE)
