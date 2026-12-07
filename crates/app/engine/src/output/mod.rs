//! Each output runs on its own thread, which owns the cpal stream (cpal
//! streams are not `Send` on every platform) and drives one
//! [`Renderer`](crate::render::Renderer).
//!
//! A device stream is paused while the engine is idle, so the OS doesn't
//! show the app as playing sound (e.g. KDE's taskbar speaker icon) and the
//! device can sleep.

mod capture;
mod device;
mod devices;
mod handle;
mod signal;
mod spec;
mod start;
mod waker;

pub(crate) use start::start;

pub(crate) use crate::OutputKind;
pub use devices::output_devices;
pub use handle::Output;
pub use signal::Signal;
pub use spec::OutputSpec;
pub use waker::Waker;

#[cfg(test)]
use std::sync::Arc;
#[cfg(test)]
use std::sync::atomic::Ordering;
#[cfg(test)]
use std::time::{Duration, Instant};

#[cfg(test)]
use cpal::ErrorKind;

#[cfg(test)]
use crate::EngineError;
#[cfg(test)]
use crate::render::Shared;

#[cfg(test)]
use capture::WavWriter;
#[cfg(all(test, target_os = "linux"))]
use device::moves_streams;
#[cfg(test)]
use device::{
    Watch, buffer_size, listed, open_device, sleeper::Pausable, sleeper::RESTART_ATTEMPTS,
    sleeper::SLEEP_AFTER, sleeper::Sleeper, stream_failed,
};

#[cfg(test)]
#[path = "../tests/output_test.rs"]
mod tests;
