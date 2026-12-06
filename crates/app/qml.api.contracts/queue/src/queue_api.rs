use crate::{QueueListener, QueueView};

/// The queue pane's API: what it shows, and when to ask again.
pub trait QueueApi: Send + Sync {
    /// The queue as it is now, with the row the player is on.
    fn view(&self) -> QueueView;

    /// Calls `listener` on every change to the view: a queue edit, a library
    /// change, or the player's row moving. It is told once at once, so it
    /// needs no separate read to catch up.
    fn subscribe(&self, listener: QueueListener);

    /// The player reports the row it is on; the session remembers it and
    /// tells the listeners when it moves.
    fn current_changed(&self, current: Option<usize>);
}
