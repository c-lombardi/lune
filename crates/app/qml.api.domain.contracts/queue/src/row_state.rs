/// What a queue row's track is to the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowState {
    /// In the library, ready to play.
    Listed,
    /// The file is gone, so playback skips it.
    Missing,
    /// The library no longer has it at all.
    Removed,
}
