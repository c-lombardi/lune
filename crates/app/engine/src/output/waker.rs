use std::sync::mpsc::Sender;

use super::Signal;
#[cfg(test)]
use std::sync::mpsc::{self, Receiver};

/// [`Output::wake`](super::Output) for threads that don't own the output.
#[derive(Clone)]
pub struct Waker(pub(super) Sender<Signal>);

impl Waker {
    pub fn wake(&self) {
        let _ = self.0.send(Signal::Wake);
    }

    /// One tied to no output, and the receiving end of its wakes.
    #[cfg(test)]
    pub fn detached() -> (Self, Receiver<Signal>) {
        let (tx, rx) = mpsc::channel();
        (Self(tx), rx)
    }
}
