# The QML side

The files here are views, not APIs. An API is a QML object a view uses
(`Columns`, `Player`, `Queue`, …); a view composes several of them, and
each object is used from several views. So the Rust side is sliced one crate
per API, and this directory is grouped one folder per role. The layer standard
this map assumes is `ARCHITECTURE.md` at the repository root; this file covers
only the QML side.

## How a view reaches an API

QML cannot see `qml.api` or `qml.api.contracts` at all. It sees exactly one
surface: the CXX-Qt bridge in `crates/app/qml.transport/`, which declares the QML object and
registers it in the module's `qmldir`. The bridge is the only place the two
worlds meet.

Take `panes/TrackPane.qml` using `TrackSelection`:

```
crates/app/qml/panes/TrackPane.qml
  uses the QML object            TrackSelection
    declared in                  crates/app/qml.transport/track_selection.rs
                                     #[qml_element] type TrackSelection = super::TrackSelectionRust
      whose methods call         crates/app/api/domain/track_selection.rs
                                     (the composition root: builds the API once, maps QVariants)
        which orchestrates       crates/app/qml.api/track_selection/   (Qt-free rules)
          through its seam       crates/app/qml.api.contracts/track_selection/
                                 (Rust traits and values; no Qt, invisible to QML)
```

So the answer to "does QML talk to `qml.api` through `qml.api.contracts`" is no:
QML talks only to the bridge, the bridge talks to the API crate, and contracts
are the Rust seam between that crate and the domain, session and data crates.
A contract crate is never imported by a `.qml` file and holds no Qt type.

The bridge declarations are therefore the inbound contract, gathered as the
module `qml.transport.contracts` (`crates/app/qml.transport.contracts/mod.rs`):
there is no `qml.src.contracts` crate, because QML cannot import Rust and a
duplicate crate could only drift from the bridge. The map below and its test are what keep
the inbound surface honest.

One name runs through the whole chain: the QML object, the Rust bridge type,
the bridge file and, where the object is sliced, its crate. `player.rs`
declares `type Player = super::PlayerRust` and implements `qml.api/player`, and
QML writes `Player`. So the relation is visible from the file names alone; the
object table below is the same relation written out, and a test reads all three
sources (`qml.transport/*.rs`, `qml/**/*.qml`, this file) and fails when they disagree.

## The object table

The complete QML surface: every object, the bridge declaring it, and the slice
implementing it. `—` means the bridge still holds its own orchestration in
`crates/app/api/domain/<feature>.rs` or `crates/app/models/domain/<feature>.rs`; two are only slices' contracts so far
(`library` and `preferences` have `qml.api.contracts/<name>` but no
`qml.api/<name>` yet).

| QML object | Bridge | Slice |
| --- | --- | --- |
| `AlbumGridModel` | `qml.transport/album_grid.rs` | — |
| `AlbumListModel` | `qml.transport/albums.rs` | — |
| `BenchProbe` | `qml.transport/bench.rs` | — |
| `Columns` | `qml.transport/columns.rs` | `qml.api/columns` |
| `Filters` | `qml.transport/filters.rs` | — |
| `GroupingBar` | `qml.transport/grouping_bar.rs` | `qml.api/grouping_bar` |
| `LeftOutModel` | `qml.transport/left_out.rs` | — |
| `Library` | `qml.transport/library.rs` | — |
| `MissingModel` | `qml.transport/missing.rs` | — |
| `Player` | `qml.transport/player.rs` | `qml.api/player` |
| `Playlists` | `qml.transport/playlists.rs` | — |
| `Preferences` | `qml.transport/preferences.rs` | — |
| `TrackProperties` | `qml.transport/track_properties.rs` | — |
| `Queue` | `qml.transport/queue.rs` | `qml.api/queue` |
| `SelfTest` | `qml.transport/self_test.rs` | — |
| `TrackSelection` | `qml.transport/track_selection.rs` | `qml.api/track_selection` |
| `WindowLayout` | `qml.transport/window_layout.rs` | `qml.api/window_layout` |

Six bridges expose no QML object and are not in the table: `clipboard.rs`,
`color_scheme.rs`, `desktop_entry.rs`, `list_model.rs`, `logging.rs` and
`single_instance.rs`. They are helpers the app calls from Rust, or base types
the models derive from.

## How a play reaches the hardware

One user action, in the order the files run: double-clicking a track in the
main pane. Each step names the file and the function that hands on; the
layers it crosses are the ones in the sections above.

1. `qml/lists/TrackRowInput.qml` — the row's double-click emits its
   `playRequested`.
2. `qml/panes/TrackPane.qml` — the list's request becomes the pane's
   `playRequested(viewIndex)`.
3. `qml/main.qml` — `onPlayRequested` calls `playView(start)`, which calls
   `Player.play("view", index)` for the row the view starts at.
4. `qml.transport/player.rs` — the bridge's `play` calls the app's composition
   root with the row.
5. `crates/app/api/domain/player/mod.rs` — `play` asks the slice for its instructions, then
   copies the new state into the QObject's properties. It holds no queue
   rules: it builds the API once from `StandardPlayerDomain`, the session
   slice (`qml.api.domain.session/player`, over the session state and one
   port: the queue pane's notice), and the data layer
   (`qml.api.domain.data/player`, over the `PlayerData` adapter there), and
   hands the result to its output. What it still owns is the Qt side:
   opening and closing the output, polling it, media keys, and covers.
6. `crates/app/qml.api/player/src/player.rs` — `Player::play`:
   - `StandardPlayerDomain::selection` (`qml.api.domain/player`) turns
     `"view"` and the row into a `Selection`.
   - `PlayerSource::replace_view` (`SessionPlayer` in
     `qml.api.domain.data/player`) takes the view's tracks as the queue's
     own entries, replaces `lune-core`'s queue with them, and returns the
     slot to play: `crates/core/src/queue.rs` `Queue::replace` orders,
     numbers, and, with shuffle on, shuffles the slots.
   - `PlayerSession::save` and `queue_edited` save the queue and tell the
     queue pane it changed.
   - the returned `Outgoing` carries `play: slot` and `queue_changed`.
7. `qml.api.contracts/player` — `Outgoing::apply` runs the instructions in
   the contract's order over the bridge's `AudioOutput`: the level, the
   seek, the entry, the stop, the pause, the queue's news, the gain. The
   bridge only carries each one out: `session::entry_of`, in the session
   state crate
   (`crates/app/qml.api.domain.session/state/src/lib.rs`),
   reads the slot's path and ReplayGain and builds the engine's `QueueEntry`,
   then
   `lune_engine::Player::play` takes it.
8. `crates/engine/src/player.rs` — `play` decodes off the UI thread
   (`engine/src/audio_output_buffer_handler.rs`), the output starts
   (`engine/src/output/`), and
   the renderer mixes the decoded ring into the device buffer
   (`engine/src/render.rs`, the final point of execution).

The return path is the poll, not a callback:

- `crates/app/api/domain/player/mod.rs` polls `lune_engine::Player::status` every 100 ms while
  playing and 250 ms stopped, and hands it to the slice as a
  `TransportStatus`.
- `crates/app/qml.api/player/src/player.rs` `status` sees a new entry or playthrough,
  makes it the queue's current row (`PlayerSource::set_current_slot`), saves
  and counts the play (`PlayerSession::track_changed`), and publishes it to
  the views that mark it (`set_now_playing`, `current_row_changed`).
- `crates/app/api/domain/player/mod.rs` `show_track` copies the returned track into the
  object's properties; the queue pane hears of the row through
  `crates/app/api/domain/queue.rs`; the library writer saves the queue
  (`crates/app/qml.api.domain.data/library/src/writer/`); and what plays after the last
  track is `PlayQueue::next_after` in the same session state crate.

## What each file uses

Measured from the files themselves, by the test in
`crates/app/tests/qml_api_map_test.rs`. `—` means the view touches no API: it is
presentation only.

| File | Objects |
| --- | --- |
| `Theme.qml` | — |
| `controls/BenchRun.qml` | — |
| `controls/CollapsingMenuItem.qml` | — |
| `controls/CollapsingMenuSeparator.qml` | — |
| `controls/CoverArt.qml` | — |
| `controls/Divider.qml` | — |
| `controls/EmptyHint.qml` | — |
| `controls/ErrorBanner.qml` | — |
| `controls/KeyToolButton.qml` | — |
| `controls/ListScrollBar.qml` | — |
| `controls/PathIcon.qml` | — |
| `controls/PlainRadioButton.qml` | — |
| `controls/PlainToolTip.qml` | — |
| `controls/ScrollingList.qml` | — |
| `controls/SelfTestRun.qml` | Filters, Library, Player, Preferences, SelfTest |
| `controls/Toast.qml` | — |
| `controls/ToggleAction.qml` | — |
| `controls/ToggleToolButton.qml` | — |
| `controls/ToolIcon.qml` | — |
| `controls/VolumeControl.qml` | Player |
| `controls/WheelScroller.qml` | Preferences |
| `dialogs/AboutDialog.qml` | — |
| `dialogs/AddFolderDialog.qml` | Library |
| `dialogs/AppDialog.qml` | — |
| `dialogs/ConfirmDialog.qml` | — |
| `dialogs/LeftOutDialog.qml` | LeftOutModel, Library |
| `dialogs/LogDialog.qml` | Preferences |
| `dialogs/NewPlaylistDialog.qml` | Filters, Playlists |
| `dialogs/NoticeDialog.qml` | — |
| `dialogs/PlaylistNameDialog.qml` | — |
| `dialogs/PreferencesDialog.qml` | Library, Preferences |
| `dialogs/PropertiesDialog.qml` | TrackProperties |
| `dialogs/ShortcutsDialog.qml` | — |
| `dialogs/UnavailableDialog.qml` | Library, MissingModel |
| `lists/AlbumDelegate.qml` | Columns, TrackSelection |
| `lists/AlbumTile.qml` | — |
| `lists/QueueDelegate.qml` | TrackSelection |
| `lists/TrackList.qml` | TrackSelection |
| `lists/TrackRowInput.qml` | TrackSelection |
| `main.qml` | BenchProbe, Library, Player, Playlists, Preferences, TrackProperties, WindowLayout |
| `menus/ColumnsMenu.qml` | Columns, WindowLayout |
| `menus/GroupingTabs.qml` | GroupingBar |
| `menus/PlaylistMenu.qml` | Playlists |
| `menus/SortMenu.qml` | Columns, Filters |
| `menus/TrackMenu.qml` | Filters, Player, Playlists, TrackProperties |
| `panes/FilterPane.qml` | Filters, Player, Playlists |
| `panes/NowPlayingBar.qml` | Player |
| `panes/QueuePane.qml` | Player, Queue, TrackSelection |
| `panes/TrackPane.qml` | AlbumGridModel, AlbumListModel, Columns, Filters, Library, Player, Playlists, TrackSelection, WindowLayout |

## Why one API per file is not the shape

The fan-out runs both ways and is the point of the split:

- `TrackPane.qml` uses nine objects; `main.qml` seven; `QueuePane.qml` three.
- `Player` is used by seven views, `Library` by six, `TrackSelection` by six,
  `Columns` by four, `Preferences` by four, `WindowLayout` by three.
- Twenty-five views use no API at all.

Giving each view its own API would mean a per-view facade object forwarding the
others, with no state of its own.

## Rules the folders impose

Moving a file off the module root changes two things, and both are handled
where they happen:

1. **Nothing is left out of the build.** `build.rs`'s `files()` walks `qml/`
   recursively, and so does the `qml_sources()` helper in
   `crates/app/tests/main_test.rs`. Both used to read one level and would silently
   drop every view in a subdirectory.
2. **A file in a subdirectory implicitly imports that subdirectory, not the
   module.** So each file that instantiates a sibling imports
   `com.lune.player` itself; the ones that use nothing from the module don't.
3. **Relative resource URLs resolve against the file's own directory**, so
   `icons/…` becomes `/qt/qml/com/lune/player/qml/icons/…` (see
   `dialogs/AboutDialog.qml`, `controls/ErrorBanner.qml`,
   `lists/QueueDelegate.qml`). `main.qml` and `Theme.qml` are unaffected.
4. **Type names come from the file name**, not its folder, so `TrackPane {`
   still resolves from every file that imports the module.
