use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use cpal::traits::StreamTrait;

use crate::render::Shared;

/// Long enough that a quick pause and resume doesn't put the stream to sleep.
pub(crate) const SLEEP_AFTER: Duration = Duration::from_secs(2);
/// A restart can fail for a moment, e.g. while the system resumes from
/// suspend, so only this many failures in a row fail the output.
pub(crate) const RESTART_ATTEMPTS: u32 = 3;

/// The part of a stream [`Sleeper`] drives, so tests can stand in for a
/// device.
pub(crate) trait Pausable {
    fn resume(&self) -> std::result::Result<(), cpal::Error>;
    fn suspend(&self) -> std::result::Result<(), cpal::Error>;
}

impl Pausable for cpal::Stream {
    fn resume(&self) -> std::result::Result<(), cpal::Error> {
        self.play()
    }

    fn suspend(&self) -> std::result::Result<(), cpal::Error> {
        self.pause()
    }
}

/// Pauses a stream once the engine has been idle for [`SLEEP_AFTER`], and
/// restarts it on a wake or as soon as the engine is busy again.
#[derive(Debug, Default)]
pub(crate) struct Sleeper {
    idle_since: Option<Instant>,
    asleep: bool,
    cannot_pause: bool,
    restart_failures: u32,
    /// [`RESTART_ATTEMPTS`] restarts failed. Like a failed stream, the output
    /// stays silent until the player is reopened.
    failed: bool,
}

impl Sleeper {
    pub(crate) fn wake(&mut self, stream: &impl Pausable, shared: &Shared) {
        self.idle_since = None;
        self.restart(stream, shared);
    }

    pub(crate) fn check(&mut self, stream: &impl Pausable, shared: &Shared, now: Instant) {
        if !shared.idle() {
            self.idle_since = None;
            // Audio can arrive without a wake, e.g. after a seek whose file
            // took longer than `SLEEP_AFTER` to open.
            self.restart(stream, shared);
            return;
        }
        if self.asleep || self.cannot_pause {
            return;
        }
        let since = *self.idle_since.get_or_insert(now);
        if now.duration_since(since) < SLEEP_AFTER {
            return;
        }
        match stream.suspend() {
            Ok(()) => self.asleep = true,
            Err(err) => {
                self.cannot_pause = true;
                tracing::info!(err = %err, "audio output keeps running while idle");
            }
        }
    }

    fn restart(&mut self, stream: &impl Pausable, shared: &Shared) {
        if !self.asleep || self.failed {
            return;
        }
        match stream.resume() {
            Ok(()) => {
                self.asleep = false;
                self.restart_failures = 0;
            }
            Err(err) if self.restart_failures + 1 < RESTART_ATTEMPTS => {
                self.restart_failures += 1;
                tracing::warn!(err = %err, "could not restart the audio output; will retry");
            }
            Err(err) => {
                self.failed = true;
                shared.output_failed.store(true, Ordering::Release);
                tracing::error!(err = %err, "could not restart the audio output");
            }
        }
    }
}
