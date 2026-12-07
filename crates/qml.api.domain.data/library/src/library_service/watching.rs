use lune_core::FolderWatcher;

pub(crate) enum Watching {
    /// Set up on a thread of its own, which sends a [`WatchSetup`] with
    /// this id. A setup whose id isn't its folder's is dropped.
    SettingUp(u64),
    /// Watching stops when it is dropped.
    Watched { _watcher: FolderWatcher },
    /// Tried again before the folder's next scan, if it is there then.
    Unwatched,
}
