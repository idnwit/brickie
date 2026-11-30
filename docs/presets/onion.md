# onion

> Peel the system into layers: inner kits model the problem without leaking how outer details solve it, so the outer details stay thin.

This preset is Onion Architecture applied recursively: the same rules at every zoom level, with
inner rings grown as reusable kits. Each principle carries its established name (see Lineage).

This preset is a guide, not a configuration. A coding agent reads it, proposes the target
project's own rules, and writes them with `brickie design` once a human approves. Reviewers use the
same principles to argue for or against a design. Nothing here is enforced until the project writes
it as rules; the project's own `brickie.toml` and its maintainers always win.

## Vocabulary

| Term | Meaning |
|---|---|
| Level | One zoom of the map: one `brickie.toml`. The root file shows the largest parts; a composite brick opens into the next level. |
| Inner (kit) | A brick that knows the problem and offers a way to solve it, but not how the outside world is reached. |
| Outer (detail) | A brick that does one concrete job with concrete tools: a feature, an adapter, a binary. |
| Edge | One brick using another. It is judged at the level where both ends are siblings. |
| Fan-in (Ca) | The number of sibling bricks that use a brick. |
| Fan-out (Ce) | The number of sibling bricks a brick uses. |
| Instability (I) | `Ce / (Ca + Ce)`, from 0 (everything leans on it, it leans on nothing) to 1 (it leans on others, nothing leans on it). |

Inner and outer are roles inside one level, not fixed layers. A kit at one level is itself an
onion when you zoom in, with its own inner kits and outer details. Two roles applied at every level
give as many rings as the system needs.

Counting: brickie does not print I. Count Ca of a kit with `brickie interface <kit>` (its items'
uses, grouped by using brick); kits are independent bricks, so no link points at them. Count the
other edges from the links in `brickie design show`. Count co-change from the version history.

## Principles

Each principle has a reason, a question a reviewer answers with yes or no, and the way brickie can
express it. What brickie cannot express is checked in review.

### P1. Inner means more stable; dependencies point inward (Dependency Rule, Stable Dependencies)

A brick is inner when it changes less often than the bricks that use it, so its I is lower. Outer
bricks depend on inner ones; an inner brick never names an outer one.

- Why: change flows outward and stops at stable code. A detail can change, or be replaced, without
  touching the core.
- Check: does an inner brick use, implement or re-export an outer one? Does an edge go from a brick
  that changes less to one that changes more?
- brickie: kits are `independent = true` bricks. Edges into them need no rule and no link; edges
  out of them need a rule and a link and may reach only another independent brick. `*` never
  matches an independent brick; name it or use its tag.

### P2. The inner layer speaks the problem, not the mechanism (Ubiquitous Language)

An inner brick's names, types and docs come from the problem domain. They never name a library,
protocol, storage engine, framework or runtime.

- A contract owns its error type, stated in domain terms; the adapter maps library errors into it.
- `async fn` in a contract is fine; naming a runtime (its spawn, handles or executors) is a leak.
- A sans-I/O core is synchronous; time and randomness come in as inputs.
- Why: a leaked mechanism ties every user of the kit to that mechanism.
- Check: if the outer implementation were replaced wholesale, would the inner brick's code or docs
  change?
- brickie: `brickie interface <kit>` shows every exported signature; read it for leaked types.

### P3. One kind of box per level, few enough to read at once

A level shows one level of abstraction: never a subsystem next to a crate, or a crate next to a
module. A `[[group]]` counts as one box. About nine boxes is the point to group them into
composites; it is a smell, not a law. Every level follows the same principles.

- Why: a reader sees one abstraction at a time, and one model fits every size.
- Check: does this level mix kinds, or need a second reading to see its shape?
- brickie: one `brickie.toml` per level; a composite (`path = "<dir>"`) opens the next level.

### P4. A kit is extracted, not predicted (Rule of Three)

Extract a kit when logic appears a second time, or at a named boundary: I/O, trust, team, third
party, or a split of pure logic from I/O for testing. Never for an imagined future user.

- Why: a speculative kit fixes the wrong interface before its users exist.
- Check: does this kit have two or more users, or sit on a named boundary?
- brickie: fan-in from `brickie interface <kit>`.

### P5. Logic inside, I/O and wiring outside, at every level

Within any brick, hard logic sits in an inner part that does no I/O; the outer part reads, writes,
wires and translates. The inner part is a module at the next level, and becomes a sibling kit only
when P4 allows.

- Why: details change most often, so they must be cheap to change, and logic without I/O is cheap
  to test.
- Check: does any function that does I/O also hold branching domain logic?
- brickie: `[[complexity]]` limits that tighten outward.

### P6. Deep kits, narrow surfaces (deep modules)

A kit exports the smallest interface its users need and hides a deep implementation. Every export
is a promise.

- Why: outer code is simple because the API is small, not because it is large.
- Check: is any export unused outside the kit, or used only by tests?
- brickie: a composite's `exports` list its public children; `brickie interface <kit>` marks unused
  items (`interface/unused`).

### P7. Boundaries are missing edges

What a brick must not see, it has no path to. Never rely on discipline where structure can say no.

- Why: a missing edge cannot leak; a convention can.
- Check: is any boundary held only by a comment or a review habit?
- brickie: nothing is allowed unless a rule allows it; leave that rule out.

### P8. Concrete choices are made at the root; the binary only boots (Composition Root)

Only a composition root picks adapters, configuration and feature sets, and passes them inward.
The root is a library (an app), so the whole system can be reused: by another binary, an embedding
product or an end-to-end test. The binary is the outermost shell: it parses arguments and
environment, starts the runtime, logging and signal handling, calls the app, and maps the result
to an exit code. Being outermost, both hold the least logic (P5).

- Why: one place knows the whole system, and that place is reusable; everything else knows only
  what it needs.
- Check: does any brick other than an app construct an adapter? Does a binary do anything but
  boot the process and call an app?
- brickie: a rule from the app tag to the adapter tag, and no other rule that targets adapters; a
  rule from the bin tag to the app tag only; the tightest limits on bins.

### P9. One brick, one purpose (Common Closure)

A brick's `desc` states a single purpose in the level's vocabulary.

- Why: a brick with two purposes changes for two reasons and couples their users.
- Check: can the `desc` be written without "and" joining unrelated jobs?
- brickie: `desc` on every brick and group.

## Patterns

Proven shapes for a kit. Pick by the "Use when" column.

| Pattern | What it is | Use when | Example |
|---|---|---|---|
| Vocabulary | Plain domain types shared by everyone: ids, values, errors | Every brick would otherwise redefine the same nouns | `Order`, `Money`, `CustomerId` |
| Sans-I/O core (functional core) | Logic that takes inputs (messages, time) and returns actions; never calls I/O itself | A state machine or protocol needs deterministic tests | A retry policy, a sync protocol, a pricing engine |
| Port + adapter | The kit declares a port (a trait, the contract); an outer adapter implements it with a concrete library | A real I/O boundary whose implementation may change | A `PaymentGateway` trait, implemented by an HTTP card gateway adapter |
| Kit | An in-house toolkit that makes outer code short | The same code appears in a second place | Atomic file writes, a form validator, a pagination helper |
| SDK | A kit for code outside the project, with a stable, versioned API | Third parties extend the system | A plugin SDK that plugin authors depend on instead of the host |
| Platform | A runtime that hosts plugins through a contract; plugins never see the host | Many features share one shape and must be added without touching the core | A job runner hosting job types, an editor hosting extensions |
| Composition root (app) | A library that chooses adapters, wires them and exposes one entry, such as `run(config)` | Once per product or executable | `shop_server::run(Config)` |
| Library-first binary | The binary boots the process (arguments, environment, runtime, logging, signals, exit code) and calls an app; nothing else | Always: every executable | `fn main() { shop_server::run(Config::from_env()) }` |

How they fit: vocabulary sits innermost; a sans-I/O core sits inside a kit; a port is the face
of a kit and an adapter is a detail; an SDK is a kit with a promise to outsiders; a platform is a
contract plus a host plus plugins; an app wires all of it and a binary boots the app.

Sans-I/O in one picture:

```rust
// kit: no socket, no clock, no async runtime
impl Session {
    pub fn handle(&mut self, now: Instant, input: Input) -> Vec<Action> { /* all the logic */ }
}

// adapter: the only place with I/O
loop {
    let input = socket.recv().await?;
    for action in session.handle(Instant::now(), input) {
        execute(action).await?;
    }
}
```

## Decisions

| You see | Do |
|---|---|
| The same logic in two outer bricks | Extract a kit at the lowest level both can see (P4). |
| A kit needs I/O | Keep the logic as a sans-I/O core or behind a port in the kit; move the I/O into an adapter (P2, P5). |
| Feature A wants feature B | Move the shared part into a kit, or let B publish a contract or events owned by a kit (platform), or merge them. If B stays, it is acting as a kit and must pass P1, P2 and P4. |
| A kit has one user and no boundary | Inline it (P4). |
| A kit changes with every feature | Split it: the stable part stays a kit; the volatile part moves into the features that change it (P1). |
| Branching logic in a binary or adapter | Move it into a sans-I/O part; leave the call (P5, P8). |
| Wiring code in `main` | Move it into an app library with one entry; `main` keeps only process boot (P8). |
| Two binaries, or a test, need the same wiring | Both call the same app; never copy wiring between binaries (P8). |
| A feature constructs its own database client | Take a contract; let the root pass the adapter (P8). |
| A kit returns a library error or row type | Replace it with a domain type; the adapter maps (P2). |
| A kit takes a contract | Accept `impl Trait` or a generic; use `dyn Trait` where the root stores a runtime choice. Never make a kit generic over a library type (P2). |
| A kit's cargo feature selects an adapter or runtime | Move the choice to the root; kit features stay additive and never name outer crates (P8). |
| Testing a kit needs a real adapter | The kit leaks (P2). Test kits with in-memory fakes, adapters with contract tests, roots end to end. |
| A level is hard to read at once | Group related boxes into composites or `[[group]]`s (P3). |
| A finding you cannot fix in code | Report the finding id to a human; never relax a rule to pass. |

## Worked example

A small shop workspace, one level of crates, outermost first:

```
bins       server-bin, cli-bin       boot the process            (outermost)
apps       server, cli               pick adapters, wire, run
adapters   pay-http, store-sql       concrete I/O
features   checkout, catalog         user-facing capabilities
kits       pricing, pay, store       logic and contracts, no I/O
vocabulary types                     shared nouns                (innermost)
```

- `types`: vocabulary (orders, money, customers).
- `pricing`: sans-I/O core (totals, discounts, taxes).
- `pay`, `store`: contracts (`PaymentGateway`, `OrderStore`).
- `checkout`, `catalog`: features; they use kits and never each other.
- `pay-http`, `store-sql`: adapters; they implement the contracts.
- `server`, `cli`: apps, the composition roots (`src/lib.rs` of `shop-server` and `shop-cli`).
- `server-bin`, `cli-bin`: binaries that only boot (`src/main.rs` of the same packages).

Eight boxes: four kits and four groups. The root `brickie.toml`:

```toml
[[brick]]
name = "types"
members = ["shop-types"]
independent = true
tags = ["kit"]
desc = "Order, money and customer vocabulary"

[[brick]]
name = "pricing"
members = ["shop-pricing"]
independent = true
tags = ["kit"]
desc = "Computes order totals without I/O"

[[brick]]
name = "pay"
members = ["shop-pay"]
independent = true
tags = ["kit"]
desc = "Payment contract and payment states"

[[brick]]
name = "store"
members = ["shop-store"]
independent = true
tags = ["kit"]
desc = "Order storage contract"

[[group]]
name = "features"
tags = ["feature"]
desc = "User-facing capabilities; peers never depend on each other"

[[brick]]
name = "checkout"
members = ["shop-checkout"]
group = "features"
desc = "Turns a cart into a paid order"

[[brick]]
name = "catalog"
members = ["shop-catalog"]
group = "features"
desc = "Lists and searches products"

[[group]]
name = "adapters"
tags = ["adapter"]
desc = "Concrete I/O behind kit contracts"

[[brick]]
name = "pay-http"
members = ["shop-pay-http"]
group = "adapters"
desc = "Card gateway over HTTP"

[[brick]]
name = "store-sql"
members = ["shop-store-sql"]
group = "adapters"
desc = "Order store on a SQL database"

[[group]]
name = "apps"
tags = ["app"]
desc = "Composition roots as libraries: pick adapters, wire, expose run"

[[brick]]
name = "server"
members = ["path:crates/shop-server/src/lib.rs"]
group = "apps"
desc = "Assembles the HTTP shop"

[[brick]]
name = "cli"
members = ["path:crates/shop-cli/src/lib.rs"]
group = "apps"
desc = "Assembles the admin commands"

[[group]]
name = "bins"
tags = ["bin"]
desc = "Executables that boot the process and call an app"

[[brick]]
name = "server-bin"
members = ["path:crates/shop-server/src/main.rs"]
group = "bins"
desc = "Boots the HTTP server process"

[[brick]]
name = "cli-bin"
members = ["path:crates/shop-cli/src/main.rs"]
group = "bins"
desc = "Boots the admin command line"

[[rule]]
from = "tag:kit"
to = "types"
reason = "Kits speak the shared vocabulary (P1, P2)"

[[rule]]
from = "tag:app"
to = "tag:feature"
reason = "Apps assemble the features (P8)"

[[rule]]
from = "tag:app"
to = "tag:adapter"
reason = "Only apps pick concrete I/O (P8)"

[[rule]]
from = "tag:bin"
to = "tag:app"
reason = "A binary only boots an app (P8)"

[[link]]
from = "pricing"
to = "types"
reason = "Prices orders"

[[link]]
from = "pay"
to = "types"
reason = "Payments carry money and order ids"

[[link]]
from = "store"
to = "types"
reason = "Stores orders"

[[link]]
from = "apps"
to = "features"
reason = "Apps serve checkout and catalog"

[[link]]
from = "apps"
to = "adapters"
reason = "Apps wire the concrete adapters"

[[link]]
from = "bins"
to = "apps"
reason = "Each binary runs its app"

[[complexity]]
bricks = "tag:kit"
cognitive = 15
nesting = 4

[[complexity]]
bricks = "tag:feature"
cognitive = 10
nesting = 3

[[complexity]]
bricks = "tag:adapter"
cognitive = 8
nesting = 3

[[complexity]]
bricks = "tag:app"
cognitive = 5
lines = 40

[[complexity]]
bricks = "tag:bin"
cognitive = 3
lines = 20
```

What the rules give:

- Features and adapters reach kits freely, because kits are independent bricks (P1).
- A kit reaches only `types`, never a feature or an adapter (P1, P2).
- No rule lets a feature reach an adapter, so a feature cannot build its own I/O (P7, P8).
- A binary reaches only apps, so all wiring is reusable as a library (P8).
- The `features` group forbids `checkout -> catalog`; `adapters`, `apps` and `bins` keep their
  peers apart the same way.
- Limits tighten outward, so logic drifts into kits (P5).

## Growing the example

When `pay` grows a sans-I/O retry engine, zoom it into a composite. Move its crates under one folder
(`crates/pay/shop-pay`, `crates/pay/shop-pay-retry`). In the parent entry, remove `members` and set
`path = "crates/pay"`: a composite owns every module under its path, and a member outside it is
`config/member-outside-parent`. Keep `independent = true` and the `kit` tag on the parent entry.
The child file opens the next level with the same principles:

```
# crates/pay/brickie.toml
exports = ["contract"]           # P6: outsiders see only the contract

[[brick]]
name = "contract"
members = ["shop-pay"]
desc = "PaymentGateway trait and payment states"

[[brick]]
name = "retry"
members = ["shop-pay-retry"]
independent = true
desc = "Sans-I/O retry and idempotency engine"
```

`contract` reaches `retry` freely; `retry` names nothing. A refund flow is a detail: it belongs in
the features, not inside the kit. Shown as text because a composite file is checked with its parent.

## Templates

Pick the smallest template that fits the level.

| Level shape | Template |
|---|---|
| Library crate | Module bricks (`mycrate::parse`); kits `independent = true` with a `kit` tag; a facade brick `members = ["path:src/lib.rs"]` reaches the kits freely; one rule `tag:kit -> <vocabulary>` and a link per kit-to-kit edge. A publishable crate's public API is never `interface/unused`. |
| Application crate or workspace | The worked example: vocabulary, kits, then groups for features, adapters, apps and bins. A package with `src/lib.rs` and `src/main.rs` splits into an app brick and a bin brick by `path:` members. |
| Platform | Contract and SDK as independent kits; the host as an adapter; plugins in a `[[group]]`, which reach the contract and SDK with no rule; one rule `tag:app -> plugins` so only the app registers them. Keep the SDK crate publishable, or every API item unused inside the workspace is reported. |
| Subsystem map (top of a large workspace) | One composite per subsystem, tagged `core`, `platform` or `app`; rules `app -> platform -> core` with a link per edge, or `independent = true` for a subsystem every other one serves. Each subsystem is its own onion inside. |

Rule rows that recur:

| Intent | Rule |
|---|---|
| Kits share the vocabulary | `from = "tag:kit"`, `to = "types"` |
| Only apps pick I/O | `from = "tag:app"`, `to = "tag:adapter"`, and no other rule targets adapters |
| Binaries only boot | `from = "tag:bin"`, `to = "tag:app"`, the only rule from bins |
| Test fakes only in tests | `from = "tag:feature"`, `to = "tag:fake"`, `scope = "test"`, plus a link with `--scope test`. `*` never matches a kit, so a kit's tests need a rule that names it. |
| Adapters implement contracts | No rule: contracts are independent kits. |
| Peers never depend on each other | Put them in one `[[group]]`. |

## Procedure

1. Classify each crate (or module) with three questions: does it name I/O, does a sibling use it,
   is it a binary? The answers give vocabulary, kit, feature, adapter, app or bin. A binary with
   wiring inside `main` is split first: the wiring moves into an app library.
2. Propose the bricks, groups, rules and limits to a human with the principle behind each. Rules
   and limits are the human's decisions.
3. `brickie design show` and take the base `N`. Write the approved design in two applies, because
   `brick add` has no `--independent` and one apply cannot `set` a brick it just added:

   ```
   brickie design apply --base N --note "onion: bricks" <<'EOF'
   group add features --tags feature --desc "User-facing capabilities"
   brick add types --kind crate --members shop-types --tags kit --desc "Order vocabulary"
   brick add pricing --kind crate --members shop-pricing --tags kit --desc "Order totals without I/O"
   brick add checkout --kind crate --members shop-checkout --group features --desc "Cart to paid order"
   EOF
   brickie design apply --base N+1 --note "onion: rules" <<'EOF'
   brick set types --independent true
   brick set pricing --independent true
   rule add tag:kit types --reason "Kits speak the shared vocabulary"
   link add pricing types --reason "Prices orders"
   limit add tag:kit --cognitive 15 --nesting 4
   EOF
   ```

4. `brickie check --measure`. Each finding is either a code fix or a design question for the human.
   A link that no rule allows is `design/link-denied`: report it; never add a rule unprompted.
5. `brickie design publish --base M` once the code matches.

## Debating a design

The principles are the shared rules of a review between a proposer and one or more critics.

1. The proposer states each brick with its role (kit or detail), its pattern and a one-line
   description in the level's vocabulary.
2. A critique names a principle, answers its check question, and points at a brick or an edge. A
   critique that names no principle is a preference, not a finding.
3. Evidence is brickie output, an exported signature, version-history co-change, or a concrete
   change scenario. A critique that rests on a hypothetical future user is rejected under P4, as a
   speculative kit would be.
4. Answer a critique by changing the design or by showing its check answers "no".
5. When two designs both pass, prefer the one with fewer bricks, rules and exports. This is only a
   tiebreak: fewer boxes never outweigh a failed check.
6. If a check still disagrees after one round, the owner decides. Record each decision with its
   reason, then write it with `brickie design`.

## Anti-patterns

| Smell | Principle broken |
|---|---|
| A `common` or `utils` kit holding unrelated things | P9 |
| A kit whose signatures name a database, HTTP or async-runtime type | P2 |
| A trait with one implementation and no boundary behind it | P4 |
| A pass-through wrapper that adds no behaviour | P4, P6 |
| A feature that calls another feature | P1, P4: it acts as a kit without qualifying |
| A binary or adapter with branching business logic | P5 |
| A feature that picks its own adapter | P8 |
| Wiring that lives only in `main`, so nothing else can run the system | P8 |
| Forty crates side by side in one level | P3 |
| A boundary kept only by a code-review comment | P7 |

## Lineage

The established names behind each part, for reading further and for arguing in shared terms.

| Part | Established name | Source |
|---|---|---|
| Rings with the core at the centre; inner rings define interfaces, outer rings implement them | Onion Architecture | Jeffrey Palermo, "The Onion Architecture" (2008) |
| Any number of rings; dependencies point inward (P1) | The Dependency Rule | Robert C. Martin, *Clean Architecture*, ch. 22 |
| Inner means more stable; `I = Ce / (Ca + Ce)` (P1) | Stable Dependencies Principle | *Clean Architecture*, ch. 14 |
| Stable bricks are abstract | Stable Abstractions Principle | *Clean Architecture*, ch. 14 |
| The problem's own words in the core (P2) | Ubiquitous Language | Eric Evans, *Domain-Driven Design* |
| Extract on repetition (P4) | Rule of Three | Martin Fowler, *Refactoring* |
| Logic without I/O, I/O at the edge (P5) | Functional Core, Imperative Shell; Sans-I/O | Gary Bernhardt (2012); Brett Cannon, "Network protocols, sans I/O" |
| Deep kits, narrow surfaces (P6) | Deep modules | John Ousterhout, *A Philosophy of Software Design* |
| Port + adapter pattern | Ports and Adapters (Hexagonal Architecture) | Alistair Cockburn (2005) |
| The app wires everything (P8) | Composition Root; the Main component | Mark Seemann; *Clean Architecture*, ch. 26 |
| Library-first binary (P8) | Separation of concerns for binary projects | *The Rust Programming Language*, ch. 12.3 |
| One brick, one purpose (P9) | Common Closure Principle | *Clean Architecture*, ch. 13 |

Boundaries as missing edges (P7), recursion per level (P3), and the kit, SDK and platform patterns
have no single established name; they are this preset's own.
