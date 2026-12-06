use std::sync::{Arc, Condvar, Mutex};

use super::lanes::Lanes;

/// Where writes wait for the writer.
#[derive(Clone, Default)]
pub struct Writes(pub(crate) Arc<(Mutex<Lanes>, Condvar)>);
