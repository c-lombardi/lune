/// What is saved once the event loop returns.
pub trait Shutdown {
    /// False while the library is unopened: then the queue in memory is empty
    /// rather than the saved one, and saving would lose it.
    fn catalog_open(&self) -> bool;
    fn save_cursor(&self);
    fn finish_saving(&self);
}
