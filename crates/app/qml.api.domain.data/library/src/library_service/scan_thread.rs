use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::alive::Alive;
use super::notify::Notify;
use super::resolve::Resolve;
use super::scan::Scan;
use crate::writer::Writes;

pub(crate) struct ScanThread {
    pub(crate) id: u64,
    pub(crate) scan: Scan,
    pub(crate) stop: Arc<AtomicBool>,
    pub(crate) alive: Arc<Alive>,
    /// Time from sending each write to the writer to its reply.
    pub(crate) writing: Cell<Duration>,
    pub(crate) writes: Writes,
    pub(crate) resolve: Resolve,
    pub(crate) notify: Notify,
}
