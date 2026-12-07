use std::sync::Arc;
use std::sync::mpsc;

use crate::render::{Renderer, Shared};
use crate::{EngineError, Result};

use super::capture::run_capture;
use super::device::run_device;
use super::{Output, OutputKind, OutputSpec};

const CAPTURE_RATES: std::ops::RangeInclusive<u32> = 8_000..=384_000;
const CAPTURE_CHANNELS: std::ops::RangeInclusive<usize> = 1..=32;

/// Starts the output. `make_renderer` is called on the output thread once the
/// output format is known, and again for each device tried after one fails
/// to open: the last call's renderer plays.
pub(crate) fn start(
    kind: OutputKind,
    shared: Arc<Shared>,
    make_renderer: impl FnMut(OutputSpec) -> Renderer + Send + 'static,
) -> Result<(Output, OutputSpec)> {
    if let OutputKind::Capture { rate, channels, .. } = &kind {
        if !CAPTURE_RATES.contains(rate) {
            return Err(EngineError::OutputConfig(format!(
                "capture rate {rate} Hz is outside {CAPTURE_RATES:?}"
            )));
        }
        if !CAPTURE_CHANNELS.contains(channels) {
            return Err(EngineError::OutputConfig(format!(
                "capture channel count {channels} is outside {CAPTURE_CHANNELS:?}"
            )));
        }
    }
    let (signals_tx, signals_rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<OutputSpec>>(1);
    let thread = std::thread::Builder::new()
        .name("lune-output".into())
        .spawn(move || match kind {
            OutputKind::Device { preferred } => run_device(
                make_renderer,
                preferred.as_deref(),
                &shared,
                &ready_tx,
                &signals_rx,
            ),
            OutputKind::Capture {
                path,
                rate,
                channels,
                realtime,
            } => run_capture(
                make_renderer,
                OutputSpec { rate, channels },
                path,
                realtime,
                &shared,
                &ready_tx,
                &signals_rx,
            ),
        })?;
    let spec = ready_rx.recv().map_err(|_| EngineError::EngineStopped)??;
    Ok((
        Output {
            signals: signals_tx,
            thread: Some(thread),
        },
        spec,
    ))
}
