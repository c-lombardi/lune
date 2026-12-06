use crate::Save;

/// Where the session sends its saves: the library writer, in the app.
///
/// The session never knows what a save becomes; it only knows that something
/// outside it takes the [`Save`]s. `flush` waits for the saves sent before it,
/// which the app calls before exiting.
pub trait SaveSink: Send {
    fn save(&self, save: Save);
    fn flush(&self);
}
