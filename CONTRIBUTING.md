# Contributing

Lune is a fast, read-only, cross-platform desktop music player in Rust. Targets: macOS, Linux (Fedora), and Windows (x64). Library is mostly M4A, MP3, FLAC.

Read `DEVELOPMENT.md` (setup, build, run) before making changes. The rules below apply to every change.

## Non-negotiables

- Never write, rename, move, or delete music files. Open them read-only. Never call lofty write APIs. The app writes only its own SQLite DB, cache, config, and log; a playlist the user exports, to the `.m3u8` or `.m3u` file they chose; and on Linux, the PulseAudio cookie when there is none, as libpulse would (`crates/pulse-cookie`).
- Audio callback: no allocation, locks, I/O, or logging. It only drains a lock-free ring buffer.
- Startup loads from SQLite. Scanning runs in the background. Lists are virtualized. Art is decoded off the UI thread.
- Gapless playback is required, and on by default. Preferences can turn it off: each track then plays out before the next one opens, as in players without gapless playback.
- No Qt types or Qt crate dependencies outside `crates/app`.
- UI is QML. Rust exposes list models and controller objects (player, search/filter, library manager, window layout) that QML only binds to and calls. No business logic in QML.

## Layout

Cargo workspace (packages are named `lune-core`, `lune-engine`, `lune-pulse-cookie`, `lune-cli`, `lune-app`, because a package named `core` would shadow Rust's built-in `core`):
- `crates/core`: scanner, lofty tags (read-only), SQLite, grouping, search, queue model
- `crates/engine`: Symphonia, rubato, cpal, ring buffer, gapless, gain stage
- `crates/pulse-cookie`: creates the PulseAudio cookie on Linux when there is none, for cpal's PulseAudio client
- `crates/cli`: developer tools. `gen-library` writes fake library rows for the track-list benchmark; `gen-audio` writes playable WAV fixtures, scans them into a library, and writes the settings that name their folder. `lune --self-test` runs the GUI self-test against such a library: it plays a track and checks the queue, filters, search and settings, prints each check, and exits non-zero if any failed.
- `crates/app`: CXX-Qt and QML. Each layer is a module with `contract.rs` (`app.<layer>.contracts`: what the rest of the app may name) and `domain/` (`app.<layer>.domain`: the implementation); `qml.transport/` is the app's contract with QML (`qml.transport.contracts`; it has no `domain/`, since the bridges are the layer):
  - `qml.transport/`: one CXX-Qt bridge per file, declaring what QML can use (each object's properties, signals, and invokable methods) and the C++ helpers Rust calls. CXX-Qt needs all of a QML module's bridges in one folder, so the code behind them lives elsewhere.
  - `api/`: `contract.rs` re-exports the payloads the bridges hold (`LibraryRust`, `PlayerRust`, …), the grouping-bar and queue surfaces the models call, and `startup::run`; `api/domain/<feature>.rs` (or `api/domain/<feature>/` when it has Qt-side parts, as `api/domain/player/` does) is the object QML uses directly, such as `api/domain/library.rs` for `Library` and `api/domain/preferences.rs` for `Preferences`, and its composition root.
  - `models/`: `contract.rs` re-exports the list-model types the bridges hold (`AlbumListModelRust`, `QueueRust`, …); `models/domain/<feature>.rs` (or `models/domain/<feature>/` if it grows) holds the model behind that view, such as `models/domain/albums.rs`, `models/domain/filters.rs`, and `models/domain/queue.rs`.
  - `data/domain/library.rs`: the library thread and the writer that saves for it, re-exported from `domain-data-library`.
  - `session/`: `contract.rs` carries the `Session` port and the change types; `mod.rs` re-exports them and delegates, and `domain.rs` implements the state and what the library writer reads back from it. Qt-thread delivery, the writer's save sink, and the engine-facing queue entry stay in `domain.rs` because they carry types from outside the contract.
  - `data/`: `contract/` declares the library-connection ports (`Connections` in `contract/connections.rs`, `Opening` in `contract/opening.rs`); `domain/` holds the gate (`domain/connections_provider.rs`), cover decoding (`domain/covers.rs`), the library thread's re-exports (`domain/library.rs`), and, in `domain/platform/`, OS and desktop integration: media keys, the file manager, the clipboard, the desktop entry, and one app per library. The points that reach Qt or the OS stay in `domain/`.
  - Helpers shared by several features sit at the root: `list_model.rs` is the list model base and `sort_menu.rs` the menu model. Otherwise helpers live with the code that uses them: the property setter is `qml.transport/property.rs`, the ticker is `api/domain/player/ticker.rs` (its only caller), and display strings and file URIs are crates in `crates/app/helper.<name>/` named by the helper, not by their consumers.
  - `main.rs` starts the app and hands off to `api/contract.rs`'s `run`; `config.rs` reads the command line and the environment once.

  Each folder is a module of the same name, so nothing needs `#[path]` to rename a module. `qml.transport/` is the exception: its dotted path is no identifier, so `main.rs` loads it as `mod transport` through `#[path = "qml.transport/mod.rs"]`, which keeps the bridges reachable as `crate::transport`. A new bridge file goes in `qml.transport/` and in `build.rs`'s list.

  The QML views themselves live in `crates/app/qml/`, grouped by role in `panes/`, `menus/`, `lists/`, `dialogs/` and `controls/`, with `main.qml` and the `Theme.qml` singleton at the root. Its `README.md` maps every file to the APIs it uses and lists the rules those folders impose. Read it before adding a view: a new file goes in its role folder, and `build.rs` finds it without being told.

  Every layer's contract stays inside the app, since only its providers implement it: `session/contract.rs` carries the `Session` port, `data/contract/` the library-connection ports, `api/contract.rs` the payloads the QML bridges hold, and `models/contract.rs` the model types. The session and data contracts carry no Qt; the api and models contracts name the payload types the Qt bridges hold. The app implements them in the `domain/` modules above.

  The vertical slices behind those objects are crates inside the app: `crates/app/qml.api/<feature>` is the API that orchestrates a feature, and `qml.api.domain`, `qml.api.domain.session`, and `qml.api.domain.data` are its layers, each with its contracts in `<path>.contracts/<feature>`. A package is named `<layer>-<feature>`. The layer is where the crate sits, read from the slice's entry point down: `crates/app/qml.api` is `api`, and under it the path names its own layers (`qml.api.domain` is `domain`, `qml.api.domain.session` is `domain.session`, `qml.api.domain.data` is `domain.data`), because `api` orchestrates, `domain` holds the rules, `.session` the state the features share, and `.data` the connections and OS they reach. Dots become `-`, a `.contracts` folder drops its dot, and a crate inside one ends in `-contracts`. The parent `crates/app` is the consumer the paths start from, so only the layers below it appear by name. So the api slice's contracts are `crates/app/qml.api.contracts/<feature>` (`api-<feature>-contracts`: the app consumes what the api slice produces), `crates/app/qml.api/queue` is `api-queue`, `qml.api.domain.data/library` is `domain-data-library`, `qml.api.domain.data.contracts/platform` is `domain-data-platform-contracts`, and `crates/app/helper.format` is `app-helper-format`. A crate that more than one feature depends on is named for the helper it produces, not for those features: the shared session state is `qml.api.domain.session/state` (`domain-session-state`), so its path does not change as features come and go. The session crates set a short `[lib] name` (`session_state`, `session_state_contracts`), which is the name their code and the linker use. A crate depends on the crates below it and on their contracts, never on a layer above it: what it needs from above is a port it declares and the app implements (`crates/app/qml.api.domain.data/library/src/contracts/`).

## Layers

Every call runs through these layers, from what the user wants to what the
machine does. A layer names its own contract; nothing calls the layer below
through its implementation.

| Layer | Where | Contract |
| --- | --- | --- |
| QML views | `crates/app/qml/` | the bridge declarations in `crates/app/qml.transport/`: the QML object names, properties, signals, and invokables; no rules |
| Transport | `crates/app/qml.transport/` | one bridge per QML object, marshalling only; `qml.transport.contracts` is `contract.rs` |
| Inbound startup | `crates/app/qml.api/startup`, `crates/app/api/domain/startup.rs` | `crates/app/qml.api.contracts/startup` |
| API | `crates/app/api/domain/<feature>.rs`, `crates/app/qml.api/<feature>` | `crates/app/api/contract.rs`, `crates/app/qml.api.contracts/<feature>` |
| Domain | `crates/app/qml.api.domain/<feature>`, rules in the unsliced `api/domain/<feature>.rs` | `crates/app/qml.api.domain.contracts/<feature>` |
| Session | `crates/app/session/mod.rs`, `crates/app/qml.api.domain.session/*` | `crates/app/session/contract.rs`, and the session slice contracts |
| Data | `crates/app/data`, `crates/app/data/domain/library.rs`, `crates/app/qml.api.domain.data/*` | `crates/app/data/contract/connections.rs`, `crates/app/data/contract/opening.rs`, and the data slice contracts |
| Engine | `crates/engine` (implementor), `crates/app/engine` (consumer) | `crates/app/engine.contracts`: `AudioPlayer` out, `PlayQueue` in |
| Core | `crates/core` (implementor), `crates/app/core` (app consumer) | `crates/app/core.contracts`: `LibraryReader`; core's value types are the shared vocabulary |
| Foundation | `lune-core`, `lune-pulse-cookie` | core's own ports live in `lune_core::contracts` |

The session is its own layer because several features share it and it outlives
each of them: it owns the catalog, view, queue, playlists, and settings the UI
shows, and announces every change. The data layer owns the connections,
cover decoding, and OS adapters. Both are behind app contract crates; the
private provider modules in `crates/app/` implement them.

### One name per feature

A feature keeps one word all the way down, and the dots say which layer each
copy belongs to. `player` is `crates/app/qml.api/player` (`api-player`),
`crates/app/qml.api.domain/player` (`domain-player`),
`crates/app/qml.api.domain.session/player` (`domain-session-player`), and
`crates/app/qml.api.domain.data/player` (`domain-data-player`), with the bridge
`crates/app/qml.transport/player.rs` declaring the object QML names `Player`.
Each `.contracts` folder beside a layer carries that same word, and its path
names the producer on the left and the consumer on the right:
`qml.api.domain.data.contracts/player` is what `domain-data-player` produces
for its callers, and `qml.api.contracts/player` is what `api-player` produces
for `lune-app`. A layer that holds only a port for a feature keeps the
feature's name too (`qml.api.domain.session.contracts/window_layout`); a folder
named for a helper is named for what it produces
(`qml.api.domain.session/state`, `crates/app/helper.format`), and
`qml.api.domain.data/platform` names a layer, the OS adapters, not a feature.

| Feature | `api` | `domain` | `session` | `data` |
| --- | --- | --- | --- | --- |
| `columns` | ✓ | ✓ | — | — |
| `grouping_bar` | ✓ | ✓ | ✓ | ✓ |
| `library` | contracts | — | — | ✓ |
| `player` | ✓ | ✓ | ✓ | ✓ |
| `preferences` | contracts | — | — | — |
| `queue` | ✓ | ✓ | ✓ | ✓ |
| `startup` | ✓ | — | — | — |
| `track_selection` | ✓ | ✓ | — | — |
| `window_layout` | ✓ | ✓ | port | ✓ |

✓ means a crate in that layer with its `.contracts` crate beside it, except
`domain-data-library`, which declares its one port in `src/contracts/`. `contracts`
and `port` mean the layer declares the seam while the rules stay in
`crates/app/api/domain/<feature>.rs`, as [What the layout still
owes](#what-the-layout-still-owes) says; — means the feature has no crate and
no seam there.

There is deliberately no `qml.src.contracts` crate, and no
`qml.transport.contracts/<feature>` one either. QML cannot import Rust; its only
inbound surface is the CXX-Qt bridge declarations in `crates/app/qml.transport`,
which name every object, property, signal, and invokable it may use. Their
contract is `crates/app/qml.transport/contract.rs`, the module
`qml.transport.contracts`, which re-exports the bridges the way `api/contract.rs`
re-exports its payloads, rather than a `.contracts` folder: a `.contracts`
folder holds crates, and the bridges cannot be one while only `crates/app` may
depend on CXX-Qt and CXX-Qt needs a QML module's bridges in one folder. The code behind that surface is
`crates/app/api/domain/<feature>.rs` or `crates/app/models/domain/<feature>.rs`.
`qml.api.contracts` is the next seam down (API to domain/session/data), not QML
to the app.
`crates/app/tests/qml_api_map_test.rs` and `crates/app/qml/README.md` keep the QML
usage map true, so adding an object or using one from a new view fails the
test until the map follows.

### Engine, core, and CLI

- **Engine.** The app talks to the audio engine only through
  `crates/app/engine.contracts` (`app-engine-contracts`). Its consumer is
  `crates/app/engine` (`app-engine`): that is the only app crate that names
  `lune_engine`, and it builds the engine's concrete `Player`, returning it as
  `Box<dyn AudioPlayer>`; it also lists output devices. `crates/app/api/domain/player/`
  imports `app_engine`, holds the boxed player, and sends commands through the
  port. The engine reads the queue through `PlayQueue`, which the app
  implements in `crates/app/session/domain.rs`. `PlayerConfig`, `Status`,
  `QueueEntry`, the output types, and the error surface live in the contract;
  the engine's decode, resample, and output internals do not.
- **Core.** `lune-core` is the foundation both binaries sit on, so its value
  types (`Library`, `Settings`, `Queue`, `Catalog`, …) are the vocabulary every
  layer may carry. The one stateful boundary the app crosses is the read-only
  library connection: `crates/app/core.contracts` (`app-core-contracts`)
  declares `LibraryReader`; `crates/app/core` (`app-core`) opens the
  connection, returns the port, and re-exports core's vocabulary. `lune-core`
  implements `LibraryReader`, and the app depends on `app-core`, not
  `lune-core` directly. A contract for every core value would only mirror the
  foundation and invert the dependency; ports core itself needs from an
  implementation stay in `lune_core::contracts` (`GainSource`).
- **CLI.** `lune-cli` is a binary nobody calls into, so it has no outward
  contract. Like `startup`, it is a composition root and uses `lune-core`
  directly; there is no layer beneath it to port.

## Maintaining the layout

The folders are the map of execution, so a change that skips them makes the map lie. Five rules hold for everything under `crates/app`:

1. **A folder's path is its access path.** In `crates/app/`, each layer is a folder with `contract.rs` (its surface) and `domain/` (its implementation, `app.<layer>.domain`); inside `domain/`, the file or folder names the feature: `api/domain/player/`, `models/domain/albums.rs`, `data/domain/library.rs`. A slice crate's folder mirrors its package path with `/` for `.` (`qml.api.domain.data.platform` is `crates/app/qml.api.domain.data/platform`). Every folder is a module of the same name (`api/domain/player/mod.rs` is `player`); only the dotted `qml.transport/` and tests use `#[path]`, since `qml.transport` is no identifier.
2. **Contracts are apart from implementations.** The values that cross a boundary live in a crate beside it, one type per file, with no Qt and no `lune-engine`, and nothing on them but the conversions that name or parse the value (`Source::from_name`). `lune-core`'s value types are the exception, as the session contracts carry `Playlist` (`Save::Playlists`). What a crate needs from a layer *above* it is a port it declares in its own `src/contracts/`, which the app implements at the composition root (`crates/app/api/domain/queue.rs` for the queue's data, `crates/app/session/domain.rs` for the library writer). The shared session and connection ports are `crates/app/session/contract.rs` and `crates/app/data/contract/connections.rs`, and the implementations are the private provider modules beside them. The audio engine's port is `crates/app/engine.contracts`; `crates/app/api/domain/player/` is the only composition root that names the engine's concrete `Player`.
3. **Dependencies point down.** `api` → `domain` → `domain.session` → `domain.data`, with the helper crates named by their consumers and `lune-core` below all of them. A layer may depend on another layer's *contracts* — they are the vocabulary it returns and reads — never on its implementation. `[dev-dependencies]` may use one, as the API's tests use the real domain.
4. **One type per file, with its impls.** A file holds one `struct`, `enum`, `trait`, or `union` and the `impl` blocks for it; a module with several types is a folder with one file per type and a `mod.rs` that re-exports them. Internal ports go in that crate's `src/contracts/`.
5. **Name the boundary, don't bury it.** A directory or package name states the relationship: `app.engine.contracts`, `app.core.contracts`, `api/contract.rs`, `session/domain.rs`. Do not add a wrapper folder that only groups one contract or one implementation; flatten it so the name is visible where it is used. Nest when the path mirrors a real access path or a module with several files (`qml.api.domain.data/...`), not to build a hierarchy for its own sake.

### Adding a QML object

1. `crates/app/qml.api.contracts/<object>/` — a crate named `api-<object>-contracts`, one file per type, re-exported from `lib.rs`.
2. `crates/app/api/domain/<object>.rs` — the object's fields and methods: it builds those contracts and calls the layers, while the Qt side stays in the bridge.
3. `crates/app/qml.transport/<object>.rs` — the CXX-Qt bridge, and its path in `build.rs`'s list (a bridge left out of that list silently doesn't exist).
4. `crates/app/tests/<object>/api_test.rs` — `crates/app/tests/` mirrors the feature folders.
5. The crate goes in the root `members` and `[workspace.dependencies]`, and in `crates/app/Cargo.toml`.

### Slicing a feature

A slice of feature `x` is `qml.api/x` (`api-x`) orchestrating and `qml.api.domain/x` (`domain-x`) holding the rules, with a contract crate for each, under the same name in every layer it reaches ([One name per feature](#one-name-per-feature)). A feature that owns state adds `qml.api.domain.session/x` (`domain-session-x`), and one that stores or reaches outside the app adds `qml.api.domain.data/x` (`domain-data-x`); a feature whose state is the session state and which stores nothing has neither, as `columns` and `track_selection` don't. The API takes its layers as `Box<dyn …>` ports, and the composition root `crates/app/api/domain/<x>.rs` is the only place that names implementations — `crates/app/api/domain/grouping_bar.rs`, `crates/app/api/domain/queue.rs`, `crates/app/api/domain/columns.rs`, `crates/app/api/domain/track_selection.rs`, `crates/app/api/domain/window_layout.rs`, `crates/app/api/domain/player/`, and `crates/app/api/domain/startup.rs` so far. A domain crate depends on its own contract and the contracts below it, never on an implementation, and its rules are tested without Qt.

### Moving or renaming a crate

Move the folder, rename the package to the formula, then update the root `members` and `[workspace.dependencies]` and every caller `cargo tree -i <old name>` finds. Do not leave a file behind that renames a module: a one-line pointer is only honest when its path is the crate's path. The `lune-*` crates are the product's libraries rather than layers: `crates/core` is used by both binaries and stays at `crates/`, while `crates/engine` and `crates/pulse-cookie` are used only by the app and sit beside it.

### Startup

`main.rs` is the process entry, and its work is a slice like any other: it
parses the command line and calls `api::contract::run`, nothing else. The
order of a launch — take the library, hand off to a running instance, open
the session, compose the QML APIs, prepare the platform, run Qt, then save —
lives in `crates/app/qml.api/startup` over the ports in
`crates/app/qml.api.contracts/startup`. The app's implementations of those
ports (the lock, the second instance, Qt, the session) are
`crates/app/api/domain/startup.rs`, so everything Qt- or platform-specific is
there and not in the rules; the session itself is behind
`crates/app/session/contract.rs` and `crates/app/session/domain.rs`. No QML file names it.

### What the layout still owes

- `player` is sliced in four: `qml.api/player` orchestrates, `qml.api.domain/player` holds the rules, `qml.api.domain.data/player` shapes the queue and the library over the `PlayerData` port, and `qml.api.domain.session/player` saves, counts plays, and tells the queue pane its row over `CurrentRowNotice`. The contracts crates carry the traits and the `Outgoing` instructions (including `Outgoing::apply`'s order). `crates/app/api/domain/player/` builds those, implements the data and audio-output ports, and is the `AudioOutput` the contract drives; its Qt side is opening, closing, polling, media keys, and covers.
- `preferences`, `library`, and `bench` still keep their rules in `crates/app/api/domain/<feature>.rs`. Each is a CXX-Qt bridge whose methods reach Qt, the engine, or the session state directly, so slicing one means declaring a port for each of those first and moving the bridge's body onto it, leaving only the property and `QVariant` marshalling behind. `window_layout` is the worked example of that: `domain-session-window-layout-contracts` is the session port, `domain-data-window-layout` owns the file, and `crates/app/api/domain/window_layout.rs` now only reads QML's arguments and sets properties.
- `columns` and `track_selection` show the shape a slice takes when the feature owns no state (the session state keeps it) and stores nothing of its own: two implementation crates, no session or data crate.
- The shared session and connection layers are behind contract crates. Peer API calls made from a composition root, such as `preferences::api::with_store`, `queue::api::current_changed`, and `grouping_bar::api::choose`, are not separate contract crates yet; a feature that grows its own state should take a port rather than reach across.
- The unsliced objects keep their marshalling in `crates/app/api/domain/<feature>.rs` and their models in `crates/app/models/domain/<feature>.rs` until each is sliced. The domain is where their rules move to; the API keeps marshalling and orchestration.
- One type per file is not true yet in `lune-core` (`scan/mod.rs`, `queue.rs`, `scan/report.rs`, `query.rs`, `tag_details.rs`, `browse/`), `lune-engine` (`player.rs`, `decoder.rs`, `source.rs`, `render.rs`, `convert.rs`), and the unsliced app modules. Split each as its slice lands: a split is a move, not a rewrite.

### Checking the layout without a build

- `cargo metadata --no-deps` — every manifest and the workspace resolve.
- `cargo fmt --all --check` — every file parses, so a module or path typo shows up.
- `cargo tree -i <crate>` — who depends on it. A layer's crate should list only the layers above it and the composition roots.
- `grep -rn '#\[path' crates/app` — tests only.

## Stack

symphonia (no system FFmpeg), cpal, rubato, rtrb, lofty, rusqlite (`bundled`, FTS5), notify, directories, souvlaki, tracing, thiserror, clap (derive, binaries' arguments), cxx-qt / cxx-qt-build / cxx-qt-lib (pinned exact versions).

## Portability

- Use `PathBuf`/`OsString`. No string-built paths. No `std::os::unix` in `core` or `engine`.
- Get DB, cache, and config paths from `lune_core` (`default_db_path` and friends, in `paths.rs`), which uses `directories` except in a portable Windows install (a `data` folder beside the exe).
- Platform code (media keys, Now Playing) sits behind a trait.
- Do not unwrap path-to-string conversions.

## Build

- Qt is pinned to 6.11 (6.11.2) on Linux and macOS, and to 6.10.3 on Windows until aqtinstall releases Qt 6.11 support for Windows: macOS and Windows use official binaries via `aqtinstall` (not Homebrew `qt` on macOS), and Fedora 44 uses `qt6-qtbase-devel` and `qt6-qtdeclarative-devel`. CXX-Qt finds Qt via the `QMAKE` env var.
- Exact setup steps live in `DEVELOPMENT.md`.
- `justfile` targets: `build`, `test`, `run`, `lint`, `fmt`.
- `cargo fmt` and `cargo clippy -- -D warnings` must pass.
- The toolchain is pinned in `rust-toolchain.toml`. `rust-version` in `Cargo.toml` (the MSRV) is checked by CI.
- Cargo skips crate versions published in the last 7 days when resolving dependencies (`.cargo/config.toml`), so a bad release has time to be caught first. For an urgent fix, take a newer one on purpose with `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update -p <crate> --precise <version>`.
- Dependencies are checked by `cargo deny check` (advisories, yanked versions, licenses, sources; `deny.toml`) and `cargo vet` (`supply-chain/`), on every change and daily. Reviews published by Mozilla, Google, Bytecode Alliance, Embark, ISRG, and Zcash are imported (`supply-chain/config.toml`) and locked in `supply-chain/imports.lock`, which CI uses as is. When a dependency is added or updated, run `cargo vet`, which also fetches their newest reviews: review the diff it names and record it with `cargo vet certify`, or, if you can't review it, exempt it with `cargo vet add-exemption <crate> <version>`.

## Tests

- Tests are part of every feature, not an afterthought. Derive them from the behavior being built.
- Cover edge cases, not just the happy path: empty and single-item inputs, boundaries, missing or malformed tags, unusual sample rates and formats, non-UTF-8 paths, and interactions such as editing the queue mid-playback.
- Test observable behavior through public APIs rather than implementation details, so tests survive refactors.
- Prefer properties over examples: state a rule that holds for every input and let `proptest` generate the inputs. Common shapes are round trips (save then load), invariants (a sort is a permutation ordered by its key, widths fill the row), model tests (random edit sequences on `Queue` compared with plain lists), hostile input (any bytes never panic), and clamps.
- Before adding a `#[test]`, look for a property, model, or table that already states the rule, and extend it: a variant in its generator, a line in its oracle (e.g. `sort_key` in `tests/browse/catalog_test.rs`), or a row in its table. Build generators from `ALL` arrays so new variants are covered without new tests. Shared generators (`arb_tracks`, `arb_grouping`, …) live in `test_util`.
- Keep example tests for what a generator can't express well: file-system and platform cases (links, non-UTF-8 paths), migrations, and slow end-to-end flows.
- Every bug fix comes with a test that fails without the fix. A pinned case in an existing table or a committed `proptest-regressions/` seed counts.
- `just test` runs everything. Run one crate's tests with `cargo test -p lune-core` or `cargo test -p lune-engine`, and one test with `cargo test -p lune-engine a_queue_edit`.
- Unit tests live in `crates/app/tests/<feature>/<module>_test.rs`, not inline. The source file ends with `#[cfg(test)] #[path = "<relative>tests/<feature>/<module>_test.rs"] mod tests;` (`../tests/...` from a feature folder, `tests/...` from the root), and the test file starts with `use super::*;`. `test_util.rs` lives in `crates/app/tests/` too. `crates/app/tests/` mirrors the feature folders. Because `tests` is still a child module, it can reach private items. Integration tests that use only the public API go in the crate's `tests/` directory.
- Tests generate their own fixtures. Use `test_util` in each crate: temp dirs, generated WAV files, and fake tags injected through `scan_using`. Don't commit media files, and don't depend on ffmpeg in tests.
- Engine timing tests drive the output buffer handler and renderer on one thread (`audio_output_buffer_handler.rs` `Sim`) instead of relying on timing. Whole-player tests use the capture sink in fast mode (`test_util::play_to_end`), which writes exactly the frames played.
- `unwrap`/`expect` are fine in tests (`clippy.toml`). Test helpers that create or remove files need `#[expect(clippy::disallowed_methods, reason = "...")]`.

## Conventions

- No `unwrap()`/`expect()` in non-test code except true invariants; the `expect` message states the invariant, so no comment is needed.
- `thiserror` in libraries, `anyhow` in binaries only.
- Logging via `tracing`, never from the audio callback.
- Use inclusive language in code, comments, docs, and UI text.
- Avoid extra comments. Only comment when a reader would likely change the code wrongly without one (a workaround, a safety or realtime constraint, code that looks like a mistake but isn't), and say why in a line or two. Don't write comments or doc comments that restate what the code or its name already says.
- The settings and window-state files must load files written by newer versions: an unknown key or a value this version can't read never makes the file unreadable, and an unreadable value falls back to its default. Settings keep unknown keys so saving writes them back. The exception is `library_folders`: an unreadable list is an error, so the app never saves over the user's folders. A file without the list (empty after a crash, or edited by hand) leaves the library as it is instead of pruning it to no folders.

## Adding a browsable field

A field the filter pane can group by. Its definition goes in `crates/core/src/browse/field.rs` and its grouping in `browse/grouping.rs`; `browse/catalog.rs`, which builds the panes from those definitions, doesn't change:

1. Add the variant to `Field`, `Field::ALL`, and `field_count` in `tests/browse/field_test.rs`, and give it an entry in `Field::def`: where its key comes from, its label, and its placeholder when the tag is missing. A text field only needs `key`, `label`, and `missing` on top of `FieldDef::TEXT`.
2. Add a `Grouping` variant that lists it (to `Grouping::ALL`, `Grouping::def`, and `grouping_count` in `tests/browse/grouping_test.rs`), and its title in `Grouping::title` in `crates/app/qml.api.domain.contracts/grouping_bar/src/grouping.rs`. The grouping bar lists `Grouping::ALL`, so it gets a button without other changes.
3. If the data isn't on `ListTrack` yet: add it to `ListTrack` and `LIST_TRACK_COLUMNS` in `query.rs`, write a migration in `db.rs`, read it in `tags.rs`, and bump `READER_VERSION`.

The proptests in `tests/browse/catalog_test.rs` run over `Grouping::ALL`, so the new grouping is tested without new tests.
