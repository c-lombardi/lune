/// What the bridge's audio output does with an [`Outgoing`](crate::Outgoing).
///
/// The bridge implements it over the engine, and over the pieces only it has:
/// an output that is still opening (a seek waits there) and the OS's Now
/// Playing display (it shows the new level). The slice names the
/// instructions and their order; carrying them out is the bridge's job.
pub trait AudioOutput {
    /// Starts (or replaces) the entry at `slot`.
    fn play(&mut self, slot: u64);

    /// Starts the entry at `slot`, at `seconds`.
    fn play_from(&mut self, slot: u64, seconds: f64);

    /// Stops playback, keeping the queue.
    fn stop(&mut self);

    /// Pauses or resumes, whichever the output is not doing.
    fn toggle_pause(&mut self);

    /// Tells the engine what plays next may have changed.
    fn queue_changed(&mut self);

    /// Asks the engine for the playing track's gain again.
    fn regain(&mut self);

    /// Moves playback to `seconds`: the open output, or the one that will
    /// open.
    fn seek(&mut self, seconds: f64);

    /// Plays at `level` (0.0 to 1.0), and shows it where the OS shows it.
    fn set_volume(&mut self, level: f64);
}
