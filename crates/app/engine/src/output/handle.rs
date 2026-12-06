use std::sync::mpsc::Sender;
use std::thread::JoinHandle;

use super::{Signal, Waker};

/// A running output thread. Dropping it stops the output.
pub struct Output {
    pub(super) signals: Sender<Signal>,
    pub(super) thread: Option<JoinHandle<()>>,
}

impl Output {
    /// Restarts a stream paused while idle. Call before anything that needs
    /// the callback to run.
    pub fn wake(&self) {
        let _ = self.signals.send(Signal::Wake);
    }

    pub fn waker(&self) -> Waker {
        Waker(self.signals.clone())
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        // An explicit stop, since a `Waker` may still hold the channel open.
        let _ = self.signals.send(Signal::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
