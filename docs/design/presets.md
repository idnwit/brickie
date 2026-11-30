# Architecture presets

Decision record for `brickie preset` and the presets in [../presets/](../presets/).

## Decisions

| Decision | Reason |
| --- | --- |
| A preset is a standalone Markdown guide of principles, patterns, a worked example, templates and a review protocol. It is never included or enforced. | brickie has no opinion about architecture; the project's rules stay its own. An agent reads the guide and proposes rules a human approves. |
| Presets are embedded in the binary and exist only in the CLI: `brickie preset` lists them, `brickie preset ID` prints one. Neither reads a project. | Agents with no repo access must reach them, like `llms.txt`. |
| `llms.txt` only says presets exist and when to use them. | One home per fact; a preset is not part of the config reference. |
| Every fenced `toml` block in a preset must load as a `brickie.toml` (unit test in `crates/cli/src/cli/preset.rs`). Composite child files are shown as plain text. | Examples cannot drift from the schema. |
| A preset states each principle with a reason, a yes/no check question and how brickie expresses it, or "review" when it cannot. | Subagents debate a design by citing a principle and answering its check; a critique without one is a preference. |
| `include` files are called shared rule files, not presets. | One meaning per word. |

## onion

Inner kits model the problem without leaking the mechanism; outer details stay thin.

Named `onion` (first drafted as `onion-kit`) after Onion Architecture (Palermo, 2008), whose
tenets it keeps; each principle names its established source in the preset's Lineage section, so
agents and reviewers argue in shared terms. Contract and adapter is called port and adapter
(Cockburn); the sans-I/O core is also the functional core (Bernhardt).

Agreed with the user: a kit is extracted on repetition or at a named boundary; two roles (kit,
detail) apply recursively per level; instability `I = Ce/(Ca+Ce)` is the stability measure,
counted by hand (brickie does not print it); patterns are named examples (vocabulary, sans-I/O,
contract and adapter, kit, SDK, platform, composition root).

Two independent reviews (principle quality; config correctness with a built fixture workspace)
changed the first draft:

| Change | Evidence |
| --- | --- |
| "Stability grows inward" merged into P1 as the definition of inner | P1 was circular without it. |
| P3: one kind per level; about nine boxes is a smell, a group counts as one box; no lower bound | The draft's own example had 10 boxes; a two-crate library is legitimate. |
| P5 recursive: logic goes to an inner part of the same brick first, to a sibling kit only when P4 allows | The draft's P5 forced extractions that P4 forbids. |
| P8 keeps only "concrete choices at the root"; thinness follows from P5 | Derivable part removed. |
| P9 cohesion added | `utils` kits were blamed on the wrong principle. |
| Fan-in counted with `brickie interface`, not links | Edges into independent bricks have no links. |
| Example: `sdk` removed, adapters and roots grouped (7 boxes) | `sdk` had no user (P4); fixture check gave `ok: 0 errors`, and planted violations gave `deps/unlinked`, `deps/cycle` and `complexity/nesting`. |
| Composite growth: crates move under the composite folder and `members` is removed | Keeping `members` gave `config/member-outside-parent`. |
| Procedure with two `apply` runs | `brick add` has no `--independent`; one apply cannot `set` a brick it adds. Verified on a fixture. |
| Library-first binary (user hint): the composition root is an app library with one entry; the binary only boots the process. Example splits `lib.rs`/`main.rs` into `apps` and `bins` groups with `path:` members (8 boxes) | All wiring is reusable as a library. Fixture check `ok: 0 errors`; a binary that touches a feature or adapter gives `deps/unlinked`. |
| Decisions rows for errors, generics, cargo features, tests; debate rules for evidence, tiebreak and stop | Gaps found in review. |
