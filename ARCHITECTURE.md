# Architecture

The tree is the architecture, and this is the project's primary organisation
standard: a reader who opens `crates/app` should see what runs, in what order,
what each layer owns, which way each dependency points, which code is pure
rules, and which types cross each boundary, without opening a file.

## Reading a path

Every dotted path is a call path, written consumer first, producer last:

```
qml.transport              qml calls transport
qml.api.contracts          qml calls the api layer's contracts
qml.api.domain.data        the api slice's domain calls its data layer
app.core.contracts         the app calls core's contracts
app.helper.format          the app calls the format helper
```

The last segment that is not `contracts` is the layer or helper that owns the
code; `contracts` marks the crate or module that layer exposes to the consumer
named before it. The prefix is the chain that leads there, so the folder nesting and
the dots are the same access path: `crates/app/qml.api.domain.data.contracts/player`
is the data layer's contract for `player`, reached by qml through api and
domain.

Two prefixes appear at the root because there are two consumers. Crates under
`crates/app/qml.*` are what the views reach through a bridge, so their chain
starts at `qml` (`crates/app/qml.api.contracts/player` is
`qml.api.contracts`). The unsliced modules and the root adapters are what the
rest of the app names, so their chain starts at `app`
(`crates/app/api.contracts/mod.rs` is `app.api.contracts`,
`crates/app/core.contracts` is `app.core.contracts`). A path never starts at the
provider: nothing is named `core.app`.

The consumer is the prefix, never a segment of the contract's own name. Where
one consumer calls a contract, that consumer leads: `crates/app/qml.models.contracts/`
is `qml.models.contracts`, the model types QML holds, beside the `models/` layer
that produces them. Where several layers call the same contract, no single run
of dots can list them — a dot between two consumers would read as a call from
one to the other, which does not exist — so the outermost consumer names it and
the table below says who else calls in:

| Contract | Consumers |
| --- | --- |
| `app.api.contracts` | `app` (`main.rs` calls `run`), `models` (the `grouping_bar` and `queue` surfaces), `qml` (the payloads the bridges hold) |
| `qml.models.contracts` | `qml` only (the model types the bridges hold) |
| `app.session.contracts` | `api`, `models`, and `session` itself (its `domain.rs` implements `Session`) |
| `app.data.contracts` | `api` (`library`), `models` (`filters`, `track_properties`), and `data` itself (the gate and cover decoding implement the ports) |

Naming a multi-consumer contract for one of its callers would move the folder
every time another layer started using it, so it keeps its layer's name under
`app`; the header of each contract repeats its callers, which keeps the table
and the tree in step.

## The transport seam

`qml.transport` is its own layer: QML calls it, and it calls `api`, `models`,
and the platform adapters. Its contract is
`crates/app/qml.transport.contracts/mod.rs`, the module
`qml.transport.contracts`, and both directions use it: QML names the objects the
bridges declare, and the app's models name the generated `qobject` base through
it (`crate::transport::contract::albums::qobject`), not through a bridge file.
`qml.transport/mod.rs` re-exports the module as its `contract`, so callers spell
it like any other layer's contract. The property setter the objects use is
re-exported there too, so no caller outside the layer names `property.rs`.

The bridges stay in the flat `qml.transport/` folder, because CXX-Qt requires
every bridge of a QML module in one folder (QTBUG-93443). The dotted folder
beside it is a module of `lune-app`, not a crate: `main.rs` loads it through
`#[path]` and the layer re-exports it, so the name still states what the path
means. A crate cannot work there: the bridges and the code behind them hold
each other's types, and `crates/app/build.rs` registers the run of bridges as
one QML module, so a second crate would either make a cycle or split that
registration. The whole layer is bridges; `qml.transport.contracts/` holds only
the surface that re-exports them.

## What the tree must keep true

- One word per feature in every layer it reaches: `player` is a bridge, a
  model, or a crate, never `track` in one place and `player` in another.
- A contract beside the layer that produces it, named for the same feature.
- A layer calls the layer below only through that layer's contracts; what it
  needs from above is a port it declares in its own `src/contracts/`.
- Rule-only code is a crate with no Qt type, so it is unit-testable without a
  window (the `qml.api.domain` crates, and the rules behind the unsliced
  objects).
- A helper is named for what it produces and lives with its only caller; one
  with several callers sits at the root.

The inventory in [One name per feature](#one-name-per-feature) is the map a
reviewer reads first: a feature with a bridge but no API crate, or an API crate
with no domain crate, shows up as a hole in its row.

Three checks hold it to this: `crates/app/tests/qml_api_map_test.rs` compares
the bridges, the views, and `crates/app/qml/README.md`;
`crates/app/tests/package_names_test.rs` derives every package name under
`crates/app` from its folder path and fails when a crate is named by hand, so
no table row can drift from the tree; and `crates/app/tests/architecture_test.rs`
reads the tree and the manifests generically — a contract folder must name its
consumers and its producer, a dotted module must be loaded by `main.rs` as the
module its path spells and be re-exported as `contract`, a crate must not depend
on an implementation above its layer, a module must not name another layer's
`domain/` except where the reason is recorded, a contract may name only other
contracts and the foundation crates, and a third-party version must live in the
root `[workspace.dependencies]` — so a folder added later is held to the same
shape rather than checked against a list of today's names. `cargo metadata --no-deps`
with `cargo tree -i` answer the rest without a build. `AGENTS.md` says what to
do when one of them fails.

## The implementations a module may name

A layer calls the layer below through that layer's `contract`, not through its
`domain/`. Two kinds of module may name an implementation, and each is one
entry with its reason in `IMPLEMENTATION_REACH` in
`crates/app/tests/architecture_test.rs`:

- **a composition root**, where an implementation is installed into a port:
  `api/domain/library.rs`, `api/domain/preferences.rs`, `api/domain/player/`,
  `api/domain/startup.rs`, and `session/domain.rs`, whose Qt side installs the
  library writer as the save sink;
- **a Qt or OS adapter the layer above drives directly**, because the contract
  that would carry it cannot name Qt: the cover cache behind
  `models/domain/albums.rs`, `models/domain/album_grid.rs`, and
  `models/domain/queue.rs`, which queues a row update on the Qt thread, and the
  clipboard and file manager behind `models/domain/track_properties.rs`. Those
  models name `crate::data::contract` for the library itself; only the adapters
  they hold are reached directly.

The list is one file and one reason per entry, never a folder or a pattern, so
a new reach is a decision. The test also fails when an entry no longer reaches
anything, so the list cannot outlive its reason.

## The ports

Every trait in this project crosses a layer: it is declared in a contract crate,
implemented in a crate on the other side of the boundary, and named together in
exactly one composition root. That is the mechanism behind "dependencies point
down" — a port lets the caller hold the callee without naming it, and (for the
upward ports) lets the layer below ask for something only the layer above has,
without depending on it.

Each row reads: **Port** — the trait; **Declared in** — the `.contracts` crate
that owns its name, or the crate's own `src/contracts/` for an internal port;
**Implemented in** — the one type that fills it; **Injected at** — the
composition root that names that type and hands it over. An implementation
crate never names the crate that injects it.

A port is **downward** when the contract sits below its caller and the
implementation is another layer down (`ColumnsApi`, `Session`), and **upward**
when the implementation sits above the contract, because the thing the port
needs belongs to the caller: `SessionSaves`, `SaveSink`, `PlayQueue`, `GainSource`,
`WindowLayoutSession`, and `AudioOutput`. The `Send + Sync` bounds are the map's
second axis: the ports that cross a thread have them, the ones that stay on the
Qt thread (`LibraryLock`, `Ui`, `AudioOutput`, `FileManager`, `MediaControls`)
do not.

### Below the app

| Port | Declared in | Implemented in | Injected at |
| --- | --- | --- | --- |
| `LibraryReader` | `crates/app/core.contracts` | `crates/app/core` (`OpenLibrary`) | `crates/app/core`'s `open_read_only`, the only way the app makes one |
| `AudioPlayer` | `crates/app/engine.contracts` | `crates/engine` (`Player`) | `crates/app/engine`'s `open`, called by `crates/app/api/domain/player/mod.rs` |
| `PlayQueue` | `crates/app/engine.contracts` | `crates/app/qml.api.domain.session/state` (`EngineQueue`) | `crates/app/api/domain/player/mod.rs`, as `app_engine::open(config, Arc::new(session::EngineQueue))` — upward: the engine names the app's queue |
| `GainSource` | `crates/core` (`lune_core::contracts`) | `crates/core` (`ReplayGain`, `Unity`) | `crates/app/api/domain/player/mod.rs`, with `session::set_gain_source(app_core::gain_source(..))` — upward: core's values, the app's settings |

### Between the app's layers

| Port | Declared in | Implemented in | Injected at |
| --- | --- | --- | --- |
| `Session` | `crates/app/session.contracts` | `crates/app/session/domain.rs` (`AppSession`) | `session/domain.rs`, the static `APP` that `current()` returns |
| `Connections` | `crates/app/data.contracts/connections.rs` | `crates/app/data/domain/connections_provider.rs` (`AppConnections`) | `connections_provider.rs`, the static that `current()` returns |
| `Opening` | `crates/app/data.contracts/opening.rs` | `crates/app/data/domain/connections_provider.rs` (`Opening`) | returned by `AppConnections::opening()`, given to the library thread's notifier |
| `SessionSaves` | `crates/app/qml.api.domain.data/library/src/contracts` | `crates/app/session/domain.rs` (`SessionForWriter`) | `crates/app/api/domain/library.rs`, as `Arc::new(SessionForWriter)` — upward |
| `SaveSink` | `crates/app/qml.api.domain.session.contracts/state/src/save_sink.rs` | `crates/app/qml.api.domain.data/library/src/writer.rs` (`Writes`) | `crates/app/session/domain.rs`'s `set_writes`, called from `crates/app/api/domain/library.rs` — upward |

### Startup

The ports `main.rs` runs before Qt exists. `crates/app/qml.api/startup` owns the
order; `crates/app/api/domain/startup.rs` fills all six.

| Port | Declared in | Implemented in | Injected at |
| --- | --- | --- | --- |
| `StartupApi` | `crates/app/qml.api.contracts/startup` | `crates/app/qml.api/startup` (`StandardStartup`) | `crates/app/api/domain/startup.rs` |
| `LibraryLock` | `crates/app/qml.api.contracts/startup` | `crates/app/api/domain/startup.rs` (`CoreLock`) | `crates/app/api/domain/startup.rs`, in `StandardStartup::new` |
| `SecondInstance` | `crates/app/qml.api.contracts/startup` | `crates/app/api/domain/startup.rs` (`RunningApp`) | same |
| `Preparation` | `crates/app/qml.api.contracts/startup` | `crates/app/api/domain/startup.rs` (`Wiring`) | same |
| `Ui` | `crates/app/qml.api.contracts/startup` | `crates/app/api/domain/startup.rs` (`QtUi`) | same |
| `Shutdown` | `crates/app/qml.api.contracts/startup` | `crates/app/api/domain/startup.rs` (`SessionShutdown`) | same |

### The QML slices

The slice crates are wired only from the unsliced `api/domain/<feature>.rs`, so
the bridges name the API object, and the API object holds `Box<dyn …>` traits
rather than the crates below it.

| Port | Declared in | Implemented in | Injected at |
| --- | --- | --- | --- |
| `ColumnsApi` | `crates/app/qml.api.contracts/columns` | `crates/app/qml.api/columns` (`Columns`) | `crates/app/api/domain/columns.rs` |
| `PlayerApi` | `crates/app/qml.api.contracts/player` | `crates/app/qml.api/player` (`Player`) | `crates/app/api/domain/player/mod.rs` |
| `QueueApi` | `crates/app/qml.api.contracts/queue` | `crates/app/qml.api/queue` (`Queue`) | `crates/app/api/domain/queue.rs`, in `init` |
| `GroupingBarApi` | `crates/app/qml.api.contracts/grouping_bar` | `crates/app/qml.api/grouping_bar` (`GroupingBar`) | `crates/app/api/domain/grouping_bar.rs` |
| `TrackSelectionApi` | `crates/app/qml.api.contracts/track_selection` | `crates/app/qml.api/track_selection` (`TrackSelection`) | `crates/app/api/domain/track_selection.rs` |
| `WindowLayoutApi` | `crates/app/qml.api.contracts/window_layout` | `crates/app/qml.api/window_layout` (`WindowLayout`) | `crates/app/api/domain/window_layout.rs` |
| `AudioOutput` | `crates/app/qml.api.contracts/player` | `crates/app/api/domain/player/mod.rs` (`Output`) | `crates/app/api/domain/player/mod.rs`, `Outgoing::apply(&mut Output(..))` — upward |
| `ColumnsDomain` | `crates/app/qml.api.domain.contracts/columns` | `crates/app/qml.api.domain/columns` (`StandardColumnsDomain`) | `crates/app/api/domain/columns.rs`, and nested inside `StandardWindowLayoutDomain` in `api/domain/window_layout.rs` |
| `PlayerDomain` | `crates/app/qml.api.domain.contracts/player` | `crates/app/qml.api.domain/player` (`StandardPlayerDomain`) | `crates/app/api/domain/player/mod.rs` |
| `QueueDomain` | `crates/app/qml.api.domain.contracts/queue` | `crates/app/qml.api.domain/queue` (`StandardQueueDomain`) | `crates/app/api/domain/queue.rs` |
| `GroupingDomain` | `crates/app/qml.api.domain.contracts/grouping_bar` | `crates/app/qml.api.domain/grouping_bar` (`StandardGroupingDomain`) | `crates/app/api/domain/grouping_bar.rs` |
| `TrackSelectionDomain` | `crates/app/qml.api.domain.contracts/track_selection` | `crates/app/qml.api.domain/track_selection` (`StandardTrackSelectionDomain`) | `crates/app/api/domain/track_selection.rs` |
| `WindowLayoutDomain` | `crates/app/qml.api.domain.contracts/window_layout` | `crates/app/qml.api.domain/window_layout` (`StandardWindowLayoutDomain`) | `crates/app/api/domain/window_layout.rs` |
| `PlayerSession` | `crates/app/qml.api.domain.session.contracts/player` | `crates/app/qml.api.domain.session/player` (`SharedPlayerSession`) | `crates/app/api/domain/player/mod.rs` |
| `QueueSession` | `crates/app/qml.api.domain.session.contracts/queue` | `crates/app/qml.api.domain.session/queue` (`SharedQueueSession`) | `crates/app/api/domain/queue.rs` |
| `GroupingSession` | `crates/app/qml.api.domain.session.contracts/grouping_bar` | `crates/app/qml.api.domain.session/grouping_bar` (`SharedGroupingSession`) | `crates/app/api/domain/grouping_bar.rs` |
| `WindowLayoutSession` | `crates/app/qml.api.domain.session.contracts/window_layout` | `crates/app/api/domain/window_layout.rs` (`SessionWindowLayout`) | `crates/app/api/domain/window_layout.rs` — upward: the window file is the app's |
| `PlayerSource` | `crates/app/qml.api.domain.data.contracts/player` | `crates/app/qml.api.domain.data/player` (`SessionPlayer`) | `crates/app/api/domain/player/mod.rs` |
| `QueueSource` | `crates/app/qml.api.domain.data.contracts/queue` | `crates/app/qml.api.domain.data/queue` (`SessionQueue`) | `crates/app/api/domain/queue.rs` |
| `GroupingStore` | `crates/app/qml.api.domain.data.contracts/grouping_bar` | `crates/app/qml.api.domain.data/grouping_bar` (`FileGroupingStore`) | `crates/app/api/domain/grouping_bar.rs` |
| `WindowStore` | `crates/app/qml.api.domain.data.contracts/window_layout` | `crates/app/qml.api.domain.data/window_layout` (`FileWindowStore`) | `crates/app/api/domain/window_layout.rs` |
| `MediaControls` | `crates/app/qml.api.domain.data.contracts/platform` | `crates/app/qml.api.domain.data/platform` (`Souvlaki`) | not injected: `media_controls::system(..)` in `api/domain/player/mod.rs` returns the boxed adapter |
| `FileManager` | `crates/app/qml.api.domain.data/platform/src/file_manager/contracts` | `crates/app/qml.api.domain.data/platform` (`System`) | not injected: `file_manager::system()` in `models/domain/track_properties.rs` |
| `PlayerData` | `crates/app/qml.api.domain.data/player/src/contracts` | `crates/app/api/domain/player/mod.rs` (`SessionPlayerData`) | `crates/app/api/domain/player/mod.rs` — upward |
| `QueueData` | `crates/app/qml.api.domain.data/queue/src/contracts` | `crates/app/api/domain/queue.rs` (`SessionQueueData`) | `crates/app/api/domain/queue.rs` — upward |
| `CurrentRowNotice` | `crates/app/qml.api.domain.session/player/src/contracts` | `crates/app/api/domain/player/mod.rs` (`QueuePaneNotice`) | `crates/app/api/domain/player/mod.rs` — upward |

The last three are internal ports: a slice crate declares what it needs from
above in its own `src/contracts/` and the app fills it, which is how a piece of
the slice stays testable without the session or Qt.

`architecture_test` holds this map to the tree, in both directions:
`the_port_map_names_every_contract_trait_and_nothing_else` reads every trait
declared in a `.contracts` crate or folder and in a crate's own `contracts/`
folder, and requires a row for each — and no row without one — so a new port
adds its row when it lands and a deleted one takes its row with it.

## Layout

Cargo workspace (packages are named `lune-core`, `lune-engine`, `lune-pulse-cookie`, `lune-cli`, `lune-app`, because a package named `core` would shadow Rust's built-in `core`):
- `crates/core`: scanner, lofty tags (read-only), SQLite, grouping, search, queue model
- `crates/engine`: Symphonia, rubato, cpal, ring buffer, gapless, gain stage
- `crates/pulse-cookie`: creates the PulseAudio cookie on Linux when there is none, for cpal's PulseAudio client
- `crates/cli`: developer tools. `gen-library` writes fake library rows for the track-list benchmark; `gen-audio` writes playable WAV fixtures, scans them into a library, and writes the settings that name their folder. `lune --self-test` runs the GUI self-test against such a library: it plays a track and checks the queue, filters, search and settings, prints each check, and exits non-zero if any failed.
- `crates/app`: CXX-Qt and QML. Each layer is a module with its contract in the dotted folder beside it (`<consumer>.<layer>.contracts`: what that consumer may name — `app.<layer>.contracts` where several layers call it, `qml.models.contracts` where only QML does) and `domain/` (`app.<layer>.domain`: the implementation); `qml.transport/` is the app's contract with QML, surfaced as the module `crates/app/qml.transport.contracts/` (`qml.transport.contracts`; it has no `domain/`, since the bridges are the layer):
  - `qml.transport/`: one CXX-Qt bridge per file, declaring what QML can use (each object's properties, signals, and invokable methods) and the C++ helpers Rust calls. CXX-Qt needs all of a QML module's bridges in one folder, so the code behind them lives elsewhere.
  - `api/`: `api.contracts/` re-exports the payloads the bridges hold (`LibraryRust`, `PlayerRust`, …), the grouping-bar and queue surfaces the models call, and `startup::run`; `api/domain/<feature>.rs` (or `api/domain/<feature>/` when it has Qt-side parts, as `api/domain/player/` does) is the object QML uses directly, such as `api/domain/library.rs` for `Library` and `api/domain/preferences.rs` for `Preferences`, and its composition root.
  - `models/`: `qml.models.contracts/` re-exports the list-model types the bridges hold (`AlbumListModelRust`, `QueueRust`, …); `models/domain/<feature>.rs` (or `models/domain/<feature>/` if it grows) holds the model behind that view, such as `models/domain/albums.rs`, `models/domain/filters.rs`, and `models/domain/queue.rs`.
  - `data/domain/library.rs`: the library thread and the writer that saves for it, re-exported from `domain-data-library`.
  - `session/`: `session.contracts/` carries the `Session` port; `mod.rs` re-exports it and the change types, and delegates, and `domain.rs` implements the state and what the library writer reads back from it. Qt-thread delivery, the writer's save sink, and the engine-facing queue entry stay in `domain.rs` because they carry types from outside the contract.
  - `data/`: `data.contracts/` declares the library-connection ports (`Connections` in `data.contracts/connections.rs`, `Opening` in `data.contracts/opening.rs`); `domain/` holds the gate (`domain/connections_provider.rs`), cover decoding (`domain/covers.rs`), the library thread's re-exports (`domain/library.rs`), and, in `domain/platform/`, OS and desktop integration: media keys, the file manager, the clipboard, the desktop entry, and one app per library. The points that reach Qt or the OS stay in `domain/`.
  - Helpers shared by several features sit at the root: `list_model.rs` is the list model base. Otherwise helpers live with the code that uses them: the sort menu is `models/domain/filters/sort_menu.rs` (its only caller), the ticker is `api/domain/player/ticker.rs` (its only caller), and display strings and file URIs are crates in `crates/app/helper.<name>/` named by the helper, not by their consumers. The bridges' property setter is `qml.transport/property.rs`, re-exported as `qml.transport.contracts::set` so the code behind an object names the transport contract, not a file beside it.
  - `main.rs` starts the app and hands off to `api::contract::run`; `config.rs` reads the command line and the environment once.

  Each folder is a module of the same name, except the dotted ones, whose names are no identifiers. `main.rs` loads each of those through `#[path]`: `qml.transport/` as `mod transport`, which keeps the bridges reachable as `crate::transport`, and every contract folder as `mod <layer>_contracts` (`qml.transport.contracts/`, `qml.models.contracts/`, `api.contracts/`, `session.contracts/`, `data.contracts/`). Each layer re-exports its own contract as `contract`, so callers still spell `crate::api::contract::…` while the tree shows `api.contracts/`. A new bridge file goes in `qml.transport/` and in `build.rs`'s list.

  The QML views themselves live in `crates/app/qml/`, grouped by role in `panes/`, `menus/`, `lists/`, `dialogs/` and `controls/`, with `main.qml` and the `Theme.qml` singleton at the root. Its `README.md` maps every file to the APIs it uses and lists the rules those folders impose. Read it before adding a view: a new file goes in its role folder, and `build.rs` finds it without being told.

  Every layer's contract stays inside the app, since only its providers implement it: `session.contracts/` carries the `Session` port, `data.contracts/` the library-connection ports, `api.contracts/` the payloads the QML bridges hold, and `qml.models.contracts/` the model types. The session and data contracts carry no Qt; the api and models contracts name the payload types the Qt bridges hold. The app implements them in the `domain/` modules above.

  The vertical slices behind those objects are crates inside the app: `crates/app/qml.api/<feature>` is the API that orchestrates a feature, and `qml.api.domain`, `qml.api.domain.session`, and `qml.api.domain.data` are its layers, each with its contracts in `<path>.contracts/<feature>`. A package is named `<layer>-<feature>`. The layer is where the crate sits, read from the slice's entry point down: `crates/app/qml.api` is `api`, and under it the path names its own layers (`qml.api.domain` is `domain`, `qml.api.domain.session` is `domain.session`, `qml.api.domain.data` is `domain.data`), because `api` orchestrates, `domain` holds the rules, `.session` the state the features share, and `.data` the connections and OS they reach. Dots become `-`, a `.contracts` folder drops its dot, and a crate inside one ends in `-contracts`. The parent `crates/app` is the outermost consumer, so a QML slice's package names only the layers below it (`qml.api` → `api`), while an app-level crate keeps the app as its prefix (`core.contracts` → `app-core-contracts`). So the api slice's contracts are `crates/app/qml.api.contracts/<feature>` (`api-<feature>-contracts`: QML consumes what the api slice produces), `crates/app/qml.api/queue` is `api-queue`, `qml.api.domain.data/library` is `domain-data-library`, `qml.api.domain.data.contracts/platform` is `domain-data-platform-contracts`, and `crates/app/helper.format` is `app-helper-format`. A crate that more than one feature depends on is named for the helper it produces, not for those features: the shared session state is `qml.api.domain.session/state` (`domain-session-state`), so its path does not change as features come and go. The session crates set a short `[lib] name` (`session_state`, `session_state_contracts`), which is the name their code and the linker use. A crate depends on the crates below it and on their contracts, never on a layer above it: what it needs from above is a port it declares and the app implements (`crates/app/qml.api.domain.data/library/src/contracts/`).

## Layers

Every call runs through these layers, from what the user wants to what the
machine does. A layer names its own contract; nothing calls the layer below
through its implementation.

| Layer | Where | Contract |
| --- | --- | --- |
| QML views | `crates/app/qml/` | the bridge declarations in `crates/app/qml.transport/`: the QML object names, properties, signals, and invokables; no rules |
| Transport | `crates/app/qml.transport/` | one bridge per QML object, marshalling only; `qml.transport.contracts` is the module `crates/app/qml.transport.contracts/mod.rs` |
| Inbound startup | `crates/app/qml.api/startup`, `crates/app/api/domain/startup.rs` | `crates/app/qml.api.contracts/startup` |
| API | `crates/app/api/domain/<feature>.rs`, `crates/app/qml.api/<feature>` | `crates/app/api.contracts/mod.rs`, `crates/app/qml.api.contracts/<feature>` |
| Domain | `crates/app/qml.api.domain/<feature>`, rules in the unsliced `api/domain/<feature>.rs` | `crates/app/qml.api.domain.contracts/<feature>` |
| Session | `crates/app/session/mod.rs`, `crates/app/qml.api.domain.session/*` | `crates/app/session.contracts/mod.rs`, and the session slice contracts |
| Data | `crates/app/data`, `crates/app/data/domain/library.rs`, `crates/app/qml.api.domain.data/*` | `crates/app/data.contracts/connections.rs`, `crates/app/data.contracts/opening.rs`, and the data slice contracts |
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
names the consumer on the left and the producer on the right:
`qml.api.domain.data.contracts/player` is what `domain-data-player` produces
for the layers before it, and `qml.api.contracts/player` is what `api-player`
produces for QML. A layer that holds only a port for a feature keeps the
feature's name too (`qml.api.domain.session.contracts/window_layout`); a folder
named for a helper is named for what it produces
(`qml.api.domain.session/state`, `crates/app/helper.format`), and
`qml.api.domain.data/platform` names a layer, the OS adapters, not a feature.

| Feature | `transport` | `models` | `api` | `domain` | `session` | `data` |
| --- | --- | --- | --- | --- | --- | --- |
| `album_grid` | ✓ | ✓ | — | — | — | — |
| `albums` | ✓ | ✓ | — | — | — | — |
| `bench` | ✓ | — | rules | — | — | — |
| `columns` | ✓ | — | ✓ | ✓ | — | — |
| `filters` | ✓ | ✓ | — | — | — | — |
| `grouping_bar` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `left_out` | ✓ | ✓ | — | — | — | — |
| `library` | ✓ | — | contracts | — | — | ✓ |
| `logging` | ✓ | — | — | — | — | — |
| `missing` | ✓ | ✓ | — | — | — | — |
| `player` | ✓ | — | ✓ | ✓ | ✓ | ✓ |
| `playlists` | ✓ | ✓ | — | — | — | — |
| `preferences` | ✓ | — | contracts | — | — | — |
| `queue` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| `self_test` | ✓ | — | rules | — | — | — |
| `startup` | — | — | ✓ | — | — | — |
| `track_properties` | ✓ | ✓ | — | — | — | — |
| `track_selection` | ✓ | — | ✓ | ✓ | — | — |
| `window_layout` | ✓ | — | ✓ | ✓ | port | ✓ |

A ✓ is a crate or module in that layer, with its `.contracts` crate or module
beside it when the layer is sliced. `rules` means the feature has no crate of its own:
its rules and marshalling stay in `crates/app/api/domain/<feature>.rs`.
`contracts` means only the contract crate exists (`qml.api.contracts/<feature>`)
while the rules stay in `api/domain/<feature>.rs`. `port` means the layer
declares the seam only (`domain-session-window-layout-contracts`). — means no
code. `domain-data-library`, `domain-data-player`, `domain-data-queue`, and
`domain-data-platform`'s `file_manager` also declare their upward ports in
their own `src/contracts/`, which is not a `.contracts` crate.

A — in the `api` column is where a row tells the reviewer something:
`album_grid`, `albums`, `filters`, `left_out`, `missing`, `playlists`, and
`track_properties` are model-only features the bridge and the `models/` layer
serve directly, and `logging` is a bridge over the root `logging.rs` with no
layer under it. Those are the features a slice would lift, and the row shows
exactly what is missing. `startup` has no bridge because no view names it: it
runs before Qt. The platform bridges (`clipboard`, `color_scheme`,
`desktop_entry`, `single_instance`) implement the `platform` adapter layer and
have no feature row. The QML object each bridge declares is mapped in
`crates/app/qml/README.md`, the view-side table this one does not repeat.

Helpers are not features and have no row: `list_model` is the base at the app
root and its bridge, `property` is the bridges' setter (`contract::set`),
`sort_menu` lives with its only caller in `models/domain/filters/`, and `state`
is the shared session helper.

There is deliberately no `qml.src.contracts` crate, and no
`qml.transport.contracts/<feature>` folder either. QML cannot import Rust; its
only inbound surface is the CXX-Qt bridge declarations in
`crates/app/qml.transport`, which name every object, property, signal, and
invokable it may use. Their contract is
`crates/app/qml.transport.contracts/mod.rs`, the module
`qml.transport.contracts`, which re-exports the bridges the way `api.contracts/`
re-exports its payloads. It is a module rather than a crate because only
`crates/app` may depend on CXX-Qt, CXX-Qt needs a QML module's bridges in one
folder, and the bridges and the code behind them name each other's types: the
bridges stay in `qml.transport/`, and the dotted folder holds the one re-export
surface rather than a crate per feature. The code behind that surface is
`crates/app/api/domain/<feature>.rs` or `crates/app/models/domain/<feature>.rs`.
`qml.api.contracts` is the next seam down (API to domain/session/data), not QML
to the app. `mod.rs` beside the bridges also re-exports the property setter, so the
code behind an object names this same module.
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

1. **A folder's path is its access path.** In `crates/app/`, each layer is a folder with its contract in the dotted folder beside it (`api.contracts/`, its surface, `app.<layer>.contracts`) and `domain/` (its implementation, `app.<layer>.domain`); inside `domain/`, the file or folder names the feature: `api/domain/player/`, `models/domain/albums.rs`, `data/domain/library.rs`. A slice crate's folder mirrors its package path with `/` for `.` (`qml.api.domain.data.platform` is `crates/app/qml.api.domain.data/platform`). Every folder is a module of the same name (`api/domain/player/mod.rs` is `player`); only the dotted `qml.transport/` and `.contracts/` folders and the tests use `#[path]`, since a dotted name is no identifier.
2. **Contracts are apart from implementations.** The values that cross a boundary live in a crate beside it, one type per file, with no Qt and no `lune-engine`, and nothing on them but the conversions that name or parse the value (`Source::from_name`). `lune-core`'s value types are the exception, as the session contracts carry `Playlist` (`Save::Playlists`). What a crate needs from a layer *above* it is a port it declares in its own `src/contracts/`, which the app implements at the composition root (`crates/app/api/domain/queue.rs` for the queue's data, `crates/app/session/domain.rs` for the library writer). The shared session and connection ports are `crates/app/session.contracts/mod.rs` and `crates/app/data.contracts/connections.rs`, and the implementations are the private provider modules beside them. The audio engine's port is `crates/app/engine.contracts`; `crates/app/api/domain/player/` is the only composition root that names the engine's concrete `Player`.
3. **Dependencies point down.** `api` → `domain` → `domain.session` → `domain.data`, with the helper crates named by their consumers and `lune-core` below all of them. A layer may depend on another layer's *contracts* — they are the vocabulary it returns and reads — never on its implementation; the few files that do are the composition roots and Qt or OS adapters listed in `IMPLEMENTATION_REACH` in `crates/app/tests/architecture_test.rs`. `[dev-dependencies]` may use one, as the API's tests use the real domain.
4. **One type per file, with its impls.** A file holds one `struct`, `enum`, `trait`, or `union` and the `impl` blocks for it; a module with several types is a folder with one file per type and a `mod.rs` that re-exports them. Internal ports go in that crate's `src/contracts/`.
5. **Name the boundary, don't bury it.** A directory or package name states the relationship: `app.engine.contracts`, `app.core.contracts`, `qml.models.contracts/`, `session/domain.rs`. A contract is always the dotted folder beside its layer, even when it holds one type, because its name is the access path; do not add any other wrapper folder that only groups one implementation, and flatten it so the name is visible where it is used. Nest when the path mirrors a real access path or a module with several files (`qml.api.domain.data/...`), not to build a hierarchy for its own sake.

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
`crates/app/session.contracts/mod.rs` and `crates/app/session/domain.rs`. No QML file names it.

### What the layout still owes

- `player` is sliced in four: `qml.api/player` orchestrates, `qml.api.domain/player` holds the rules, `qml.api.domain.data/player` shapes the queue and the library over the `PlayerData` port, and `qml.api.domain.session/player` saves, counts plays, and tells the queue pane its row over `CurrentRowNotice`. The contracts crates carry the traits and the `Outgoing` instructions (including `Outgoing::apply`'s order). `crates/app/api/domain/player/` builds those, implements the data and audio-output ports, and is the `AudioOutput` the contract drives; its Qt side is opening, closing, polling, media keys, and covers.
- `preferences`, `library`, `bench`, and `self_test` still keep their rules in `crates/app/api/domain/<feature>.rs`; `logging` has no rules below its bridge at all, only the root `logging.rs` it forwards to. Each is a CXX-Qt bridge whose methods reach Qt, the engine, or the session state directly, so slicing one means declaring a port for each of those first and moving the bridge's body onto it, leaving only the property and `QVariant` marshalling behind. `window_layout` is the worked example of that: `domain-session-window-layout-contracts` is the session port, `domain-data-window-layout` owns the file, and `crates/app/api/domain/window_layout.rs` now only reads QML's arguments and sets properties.
- `columns` and `track_selection` show the shape a slice takes when the feature owns no state (the session state keeps it) and stores nothing of its own: two implementation crates, no session or data crate.
- The shared session and connection layers are behind contract crates. Peer API calls made from a composition root, such as `preferences::api::with_store`, `queue::api::current_changed`, and `grouping_bar::api::choose`, are not separate contract crates yet; a feature that grows its own state should take a port rather than reach across.
- The unsliced objects keep their marshalling in `crates/app/api/domain/<feature>.rs` and their models in `crates/app/models/domain/<feature>.rs` until each is sliced. The domain is where their rules move to; the API keeps marshalling and orchestration.
- One type per file is not true yet in `lune-core` (`scan/mod.rs`, `queue.rs`, `scan/report.rs`, `query.rs`, `tag_details.rs`, `browse/`), `lune-engine` (`player.rs`, `decoder.rs`, `source.rs`, `render.rs`, `convert.rs`), and the unsliced app modules. Split each as its slice lands: a split is a move, not a rewrite.

### Checking the layout without a build

- `cargo metadata --no-deps` — every manifest and the workspace resolve.
- `cargo fmt --all --check` — every file parses, so a module or path typo shows up.
- `cargo tree -i <crate>` — who depends on it. A layer's crate should list only the layers above it and the composition roots.
- `cargo test -p lune-app architecture` — contract folder names, `#[path]`
  loading, contract re-exports, dependency direction, which modules may name
  another layer's `domain/`, and where a third-party version is declared.
- `cargo test -p lune-app package_names` — every crate is named for its path,
  so the inventory below still describes the tree.
- `grep -rn '#\[path' crates/app` — tests, and `main.rs`'s dotted `qml.transport` and `.contracts` modules.

