# The QML side

The files here are views, not APIs. An API is a QML object a view uses
(`Columns`, `Player`, `Queue`, …); a view composes several of them, and
each object is used from several views. So the Rust side is sliced one crate
per API, and this directory is grouped one folder per role.

## How a view reaches an API

QML cannot see the API crates or their contracts at all. It sees exactly one
surface: the CXX-Qt bridge in `crates/app/transport/`, which declares the QML
object and registers it in the module's `qmldir`. The bridge is the only place
the two worlds meet.

Take `panes/TrackPane.qml` using `TrackSelection`:

```
crates/app/qml/panes/TrackPane.qml
  uses the QML object            TrackSelection
    declared in                  crates/app/transport/track_selection.rs
                                 #[qml_element] type TrackSelection = super::TrackSelectionRust
      whose methods call         crates/app/api/track_selection.rs
                                 (the composition root: builds the API once, maps QVariants)
        which orchestrates       crates/app/track_selection/api/    (Qt-free rules)
          through its seam       crates/app/track_selection/api.contracts/
                                 (Rust traits and values; no Qt, invisible to QML)
```

So the answer to "does QML talk to the API through its contracts" is no:
QML talks only to the bridge, the bridge talks to the API crate, and contracts
are the Rust seam between that crate and the domain, session and data crates.
A contract crate is never imported by a `.qml` file and holds no Qt type.

The bridge declarations are therefore the inbound contract: there is no
`qml.src.contracts` crate, because QML cannot import Rust and a duplicate crate
could only drift from the bridge. The map below and its test are what keep the
inbound surface honest.

One name runs through the whole chain: the QML object, the Rust bridge type,
the bridge file and, where the object is sliced, its crate. `player.rs`
declares `type Player = super::PlayerRust` and implements
`crates/app/player/api`, and QML writes `Player`. So the relation is visible
from the file names alone; the object table below is the same relation written
out, and a test reads all three sources (`transport/*.rs`, `qml/**/*.qml`,
this file) and fails when they disagree.

## The object table

The complete QML surface: every object, the bridge declaring it, and the slice
implementing it. `—` means the bridge still holds its own orchestration in
`crates/app/api/<feature>.rs` or `crates/app/models/<feature>.rs`; two are only
slices' contracts so far (`library` and `preferences` have
`crates/app/library/api.contracts` and `crates/app/preferences/api.contracts`
but no `api` yet).

| QML object | Bridge | Slice |
| --- | --- | --- |
| `AlbumGridModel` | `transport/album_grid.rs` | — |
| `AlbumListModel` | `transport/albums.rs` | — |
| `BenchProbe` | `transport/bench.rs` | — |
| `Columns` | `transport/columns.rs` | `app/columns/api` |
| `Filters` | `transport/filters.rs` | — |
| `GroupingBar` | `transport/grouping_bar.rs` | `app/grouping_bar/api` |
| `LeftOutModel` | `transport/left_out.rs` | — |
| `Library` | `transport/library.rs` | — |
| `MissingModel` | `transport/missing.rs` | — |
| `Player` | `transport/player.rs` | `app/player/api` |
| `Playlists` | `transport/playlists.rs` | — |
| `Preferences` | `transport/preferences.rs` | — |
| `TrackProperties` | `transport/track_properties.rs` | — |
| `Queue` | `transport/queue.rs` | `app/queue/api` |
| `SelfTest` | `transport/self_test.rs` | — |
| `TrackSelection` | `transport/track_selection.rs` | `app/track_selection/api` |
| `WindowLayout` | `transport/window_layout.rs` | `app/window_layout/api` |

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
4. `transport/player.rs` — the bridge's `play` calls the app's composition
   root with the row.
5. `crates/app/api/player/mod.rs` — `play` asks the slice for its instructions,
   then copies the new state into the QObject's properties. It holds no queue
   rules: it builds the API once from `StandardPlayerDomain`, the session
   slice (`crates/app/player/session`, over the session state and one port:
   the queue pane's notice), and the data layer (`crates/app/player/data`, over
   the `PlayerData` adapter there), and hands the result to its output. What it
   still owns is the Qt side: opening and closing the output, polling it, media
   keys, and covers.
6. `crates/app/player/api/src/player.rs` — `Player::play`:
   - `StandardPlayerDomain::selection` (`crates/app/player/domain`) turns
     `"view"` and the row into a `Selection`.
   - `PlayerSource::replace_view` (`SessionPlayer` in
     `crates/app/player/data`) takes the view's tracks as the queue's own
     entries, replaces `lune-core`'s queue with them, and returns the slot to
     play: `crates/core/src/queue.rs` `Queue::replace` orders, numbers, and,
     with shuffle on, shuffles the slots.
   - `PlayerSession::save` and `queue_edited` save the queue and tell the
     queue pane it changed.
   - the returned `Outgoing` carries `play: slot` and `queue_changed`.
7. `crates/app/player/api.contracts` — `Outgoing::apply` runs the instructions
   in the contract's order over the bridge's `AudioOutput`: the level, the
   seek, the entry, the stop, the pause, the queue's news, the gain. The
   bridge only carries each one out: `session::entry_of`, in the session
   state crate
   (`crates/app/bench+library+player+preferences+queue+startup+window_layout/session/src/lib.rs`),
   reads the slot's path and ReplayGain and builds the engine's `QueueEntry`,
   then
   `lune_engine::Player::play` takes it.
8. `crates/engine/src/player.rs` — `play` decodes off the UI thread
   (`engine/src/audio_output_buffer_handler.rs`), the output starts
   (`engine/src/output/`), and
   the renderer mixes the decoded ring into the device buffer
   (`engine/src/render.rs`, the final point of execution).

The return path is the poll, not a callback:

- `crates/app/api/player/mod.rs` polls `lune_engine::Player::status` every 100
  ms while playing and 250 ms stopped, and hands it to the slice as a
  `TransportStatus`.
- `crates/app/player/api/src/player.rs` `status` sees a new entry or
  playthrough, makes it the queue's current row (`PlayerSource::set_current_slot`),
  saves and counts the play (`PlayerSession::track_changed`), and publishes it
  to the views that mark it (`set_now_playing`, `current_row_changed`).
- `crates/app/api/player/mod.rs` `show_track` copies the returned track into
  the object's properties; the queue pane hears of the row through
  `crates/app/api/queue.rs`; the library writer saves the queue
  (`crates/app/library/data/src/writer/`); and what plays after the last
  track is `PlayQueue::next_after` in the same session state crate.

## What each file uses

Measured from the files themselves, by the test in
`crates/app/tests/qml_api_map_test.rs`. `—` means the view touches no API: it
is presentation only.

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
   `crates/app/tests/main_test.rs`. Both used to read one level and would
   silently drop every view in a subdirectory.
2. **A file in a subdirectory implicitly imports that subdirectory, not the
   module.** So each file that instantiates a sibling imports
   `com.lune.player` itself; the ones that use nothing from the module don't.
3. **Relative resource URLs resolve against the file's own directory**, so
   `icons/…` becomes `/qt/qml/com/lune/player/qml/icons/…` (see
   `dialogs/AboutDialog.qml`, `controls/ErrorBanner.qml`,
   `lists/QueueDelegate.qml`). `main.qml` and `Theme.qml` are unaffected.
4. **Type names come from the file name**, not its folder, so `TrackPane {`
   still resolves from every file that imports the module.
