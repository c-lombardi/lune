/// Where the queue pane hears which row the player is on.
///
/// The app implements it over the queue's API object, so this crate never
/// names Qt or another slice's bridge.
pub trait CurrentRowNotice: Send + Sync {
    /// Makes `row` the row the queue pane marks, or clears the mark.
    fn row_changed(&self, row: Option<usize>);
}
