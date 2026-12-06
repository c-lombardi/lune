/// What the session tells its listeners changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// The library loaded or changed.
    Catalog,
    /// The main pane's view shows something else, from its start.
    View,
    /// The main pane's view is the same selection with the library changed
    /// underneath (a rescan), so the list keeps its position.
    ViewRefreshed,
    Missing,
    /// What the scans saw but didn't add changed.
    LeftOut,
    Playlists,
    /// The queue's contents, order, or shuffle. The current item is
    /// `Player.queueIndex`.
    Queue,
    /// Tracks were taken out of the queue: the player tells the engine and
    /// saves it, as after its own edits.
    QueueForgot,
    Played,
    Browse,
    Columns,
    OutputDevice,
    Gapless,
    ReplayGain,
    Folders,
    NowPlaying,
}
