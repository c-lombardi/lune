# Working in this repository

`ARCHITECTURE.md` is the standard; read it before adding a folder, a crate, or a
dependency. This file is the short version for an agent, and it names the check
that catches each mistake.

## The tree is the map

A path is an access path, consumer first, producer last, with dots for layers:
`qml.models.contracts` is what `qml` calls of `models/`, and
`qml.api.domain.data/library` is the data layer of the api slice that QML
reaches. The last segment before `.contracts` is the producer; the segments
before it are the consumers. Nothing is named for a provider (`core.app` is
wrong), and a contract with several consumers sits at the app root
(`app.api.contracts`), because one dotted name cannot list sibling consumers
without reading as a call between them.

Three checks keep it true, all under `crates/app/tests/`:

| Check | What it holds |
| --- | --- |
| `architecture_test` | contract folder naming, `#[path]` loading, contract re-export, dependency direction, contract boundaries, one version per third-party crate, which modules may name another layer's `domain/`, and that `ARCHITECTURE.md`'s port map lists every contract trait |
| `package_names_test` | every crate's package name is derived from its folder path |
| `qml_api_map_test` | every QML view, bridge, and object is the one `crates/app/qml/README.md` documents |

Run them with `cargo test -p lune-app architecture`, `… package_names`, and
`… qml_api_map`.

## Adding a module

A module under `crates/app` is one of these, and its folder says which:

- a layer implementation: `<layer>/domain/<feature>.rs`, or
  `<layer>/domain/<feature>/` once it holds several files;
- a layer's contract: `<layer>.contracts/mod.rs` (or
  `<consumer>.<layer>.contracts/mod.rs` when one consumer is all that calls it),
  which must be loaded in `main.rs` through `#[path]` and re-exported by the
  layer as `contract` so callers spell `crate::<layer>::contract::…`;
- a QML bridge: `qml.transport/<object>.rs`, and its path in `build.rs`'s bridge
  list (a bridge left out of that list silently does not exist);
- a helper with one caller: beside that caller. A helper several callers share
  is a crate named for what it produces (`helper.format`), not for them.

A contract is never a `contract.rs` file, never a folder holding both `mod.rs`
and `Cargo.toml`, and never named for a producer that is not the folder beside
it. `architecture_test` fails on all three.

## Adding a crate

A crate is a folder whose path is its package name: dots become `-`, `_`
becomes `-`, `contracts` goes last, and an app-level crate is prefixed `app-`.
A QML slice is `qml.api/<feature>` (`api-<feature>`), `qml.api.domain/<feature>`
(`domain-<feature>`), and, when it owns state or storage,
`qml.api.domain.session/<feature>` (`domain-session-<feature>`) and
`qml.api.domain.data/<feature>` (`domain-data-<feature>`), each with its
contract in the matching `<path>.contracts/<feature>`
(`…-contracts`). Then:

1. It goes in the root `members` and `[workspace.dependencies]`, and in
   `crates/app/Cargo.toml` for the binary.
2. It may depend on its own contract and on the contracts of the layers it
   calls. An implementation may depend on implementations at or below its own
   layer, never above it.
3. A contract may name only other contracts and the foundation crates
   (`lune-core`, `lune-pulse-cookie`, `thiserror`) — no Qt, no OS, no engine.

## Reaching into another layer

Call the layer below through its `contract`, never its `domain/`: a module may
name another layer's `domain/` only when it is a composition root installing an
implementation into a port, or a Qt or OS adapter that the contract able to
carry it cannot name. Either way the file is one entry, with its reason, in
`IMPLEMENTATION_REACH` in `crates/app/tests/architecture_test.rs`. The test
fails both ways: a reach that is not recorded, and an entry that no longer
reaches anything, so the table cannot outlive its reason. Do not widen an entry
to a folder or a pattern.

## A new third-party dependency

Choose the layer that adapts it before writing the line, because the tests only
check placement, not intent:

1. **Contracts never carry it.** `*.contracts` may use `lune-core`'s vocabulary,
   `thiserror`, and other contracts. If the type would cross a boundary, give the
   contract its own value and convert in the adapter.
2. **Rules stay pure.** A `qml.api.domain/<feature>` crate holds rules and no Qt,
   no OS, no engine, so it is testable without a window.
3. **Adapters live low.** The OS and desktop go in
   `crates/app/data/domain/platform/`; storage and decoding in
   `crates/app/data/domain/`; the audio engine in `crates/app/engine/`; Qt in
   `crates/app/qml.transport/`. One third-party crate, one adapter.
4. **One version, one place.** Add it to the root `[workspace.dependencies]` and
   name it `name.workspace = true` in exactly one package. If it cannot be
   shared because it is platform-specific, put it under
   `[target.'cfg(...)'.dependencies]` and add it to `UNSHARED_THIRD_PARTY` in
   `crates/app/tests/architecture_test.rs` with a reason.
5. **A port before plumbing.** When the dependency needs a layer to call it, the
   calling layer declares a port in its own `src/contracts/` and the adapter
   implements it, rather than the caller naming the crate.

The dependency decides the shape of the code it brings:

- a new capability for one feature: a module in the adapter layer
  (`data/domain/<feature>.rs`) plus its payloads in that layer's `.contracts`;
- a capability several features share: a crate named for what it produces
  (`helper.<name>`, or a `<layer>.contracts` folder), never for its first caller;
- a new feature that needs its own state and storage: a full slice, one folder
  per layer it reaches, with the same word in each.

If `cargo test -p lune-app architecture` fails, the message names the path and
the rule it broke; fix the tree, not the test.

## Checks before handing work over

- `cargo build -p lune-app` — the bridges and QML build (needs the Qt toolchain).
- `cargo test -p lune-app architecture` — the tree still states where it lives.
- `cargo test -p lune-app package_names` — every package matches its path.
- `cargo test -p lune-app qml_api_map` — the QML map still matches the views.
- `cargo metadata --no-deps` and `cargo tree -i <crate>` — who depends on what,
  without a build.
