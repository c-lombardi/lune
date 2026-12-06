use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use super::alive::Alive;
use super::scan::Scan;

pub(crate) struct Running {
    pub(crate) id: u64,
    pub(crate) scan: Scan,
    pub(crate) stop: Arc<AtomicBool>,
    pub(crate) alive: Arc<Alive>,
}
