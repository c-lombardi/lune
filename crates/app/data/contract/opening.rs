/// Whether the library thread opened the library.
///
/// Dropping it without [`Opening::opened`] says it didn't, so a worker never
/// waits for a library thread that ended or never started.
pub trait Opening: Send + Sync {
    fn opened(&self, opened: bool);
}
