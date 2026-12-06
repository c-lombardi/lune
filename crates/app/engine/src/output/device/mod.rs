//! Opening a cpal device stream and keeping it alive: the preferred-device
//! watch, the idle sleeper, and the stream/pause helpers behind them.

use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample};

use crate::render::{Renderer, Shared};
use crate::{EngineError, Result};

use super::{OutputSpec, Signal};
use sleeper::Sleeper;

pub(super) mod sleeper;

/// Largest callback buffer converted in one pass for non-f32 devices.
const SCRATCH_SAMPLES: usize = 1 << 16;
const IDLE_CHECK: Duration = Duration::from_millis(250);
/// How often an output checks whether the preferred device it watches is
/// connected.
const PREFERRED_CHECK: Duration = Duration::from_secs(5);
/// How much audio a PulseAudio stream asks for at a time; it holds twice
/// this. Left to the server, it holds about 2 seconds, so a pause, seek, or
/// volume change is heard that late.
#[cfg(target_os = "linux")]
const PULSE_REQUEST: Duration = Duration::from_millis(50);

pub(super) fn run_device(
    mut make_renderer: impl FnMut(OutputSpec) -> Renderer,
    preferred: Option<&str>,
    shared: &Shared,
    ready: &mpsc::SyncSender<Result<OutputSpec>>,
    signals: &Receiver<Signal>,
) {
    let host = cpal::default_host();
    let find = |id: &str| {
        let id = id.parse::<cpal::DeviceId>().ok()?;
        host.device_by_id(&id)
    };
    let opened = open_device(
        preferred,
        find,
        || host.default_output_device(),
        |device| build_device_stream(device, host.id(), &mut make_renderer),
    );
    let (stream, mut watch) = match opened {
        Ok(((stream, spec), watch)) => {
            let _ = ready.send(Ok(spec));
            match watch {
                Watch::Removal if !moves_streams(host.id()) => (stream, Watch::Nothing),
                watch => (stream, watch),
            }
        }
        Err(err) => {
            let _ = ready.send(Err(err));
            return;
        }
    };
    let mut sleeper = Sleeper::default();
    let mut checked = Instant::now();
    loop {
        match signals.recv_timeout(IDLE_CHECK) {
            Ok(Signal::Wake) => sleeper.wake(&stream, shared),
            Err(RecvTimeoutError::Timeout) => {
                let now = Instant::now();
                sleeper.check(&stream, shared, now);
                if let Some(preferred) = preferred.filter(|_| watch != Watch::Nothing)
                    && now.duration_since(checked) >= PREFERRED_CHECK
                {
                    checked = now;
                    let ids = host
                        .output_devices()
                        .map(|devices| devices.filter_map(|device| device.id().ok()));
                    if let Some(connected) = listed(ids, preferred) {
                        let (next, back) = watch.next(connected);
                        if back {
                            tracing::info!(
                                preferred,
                                "the preferred audio output is connected again"
                            );
                            shared.preferred_back.store(true, Ordering::Release);
                        } else if next != watch {
                            tracing::info!(
                                preferred,
                                "the preferred audio output went away; the sound server plays the stream elsewhere"
                            );
                        }
                        watch = next;
                    }
                }
            }
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(stream);
}

/// What an output watches its preferred device for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Watch {
    /// None is preferred, or it is connected but won't open (e.g. held by
    /// another app): it would be found at once, and fail again.
    Nothing,
    /// The default plays in its place, until it is connected again.
    Return,
    /// It plays, until it goes away. Only on hosts that [`moves_streams`].
    Removal,
}

impl Watch {
    /// The watch after a check that found the preferred device `connected`,
    /// and whether to tell the player that it is back.
    pub(super) fn next(self, connected: bool) -> (Self, bool) {
        match (self, connected) {
            (Self::Return, true) => (Self::Nothing, true),
            (Self::Removal, false) => (Self::Return, false),
            (watch, _) => (watch, false),
        }
    }
}

/// Whether `id` is among the listed devices, or `None` if the listing
/// failed, which says nothing about whether it is connected.
pub(super) fn listed<E>(
    ids: std::result::Result<impl Iterator<Item = impl std::fmt::Display>, E>,
    id: &str,
) -> Option<bool> {
    Some(ids.ok()?.any(|listed| listed.to_string() == id))
}

/// Whether the host moves a stream whose device goes away to another device
/// instead of failing it, so the output has to notice that itself to move
/// back when the device returns.
pub(super) fn moves_streams(host: cpal::HostId) -> bool {
    #[cfg(target_os = "linux")]
    return host == cpal::HostId::PulseAudio;
    #[cfg(not(target_os = "linux"))]
    {
        let _ = host;
        false
    }
}

/// Opens `preferred` if it is connected and opens, else the default, and
/// says what to watch the preferred device for.
pub(super) fn open_device<D, T>(
    preferred: Option<&str>,
    find: impl Fn(&str) -> Option<D>,
    default: impl FnOnce() -> Option<D>,
    mut open: impl FnMut(&D) -> Result<T>,
) -> Result<(T, Watch)> {
    let watch = match preferred.map(|id| (id, find(id))) {
        None => Watch::Nothing,
        Some((_, Some(device))) => match open(&device) {
            Ok(opened) => return Ok((opened, Watch::Removal)),
            Err(err) => {
                tracing::warn!(
                    preferred,
                    %err,
                    "could not open the preferred audio output; using the default"
                );
                Watch::Nothing
            }
        },
        Some((_, None)) => {
            tracing::warn!(
                preferred,
                "the preferred audio output isn't connected; using the default"
            );
            Watch::Return
        }
    };
    let device = default().ok_or(EngineError::NoOutputDevice)?;
    open(&device).map(|opened| (opened, watch))
}

/// The buffer to ask `host` for: the host's own choice, except on
/// PulseAudio, whose server would buffer seconds.
pub(super) fn buffer_size(
    host: cpal::HostId,
    supported: &cpal::SupportedBufferSize,
    rate: u32,
) -> cpal::BufferSize {
    #[cfg(target_os = "linux")]
    if host == cpal::HostId::PulseAudio {
        let frames = u32::try_from(crate::units::duration_to_frames(PULSE_REQUEST, rate))
            .unwrap_or(u32::MAX);
        return cpal::BufferSize::Fixed(match supported {
            cpal::SupportedBufferSize::Range { min, max } => frames.clamp(*min, (*max).max(*min)),
            cpal::SupportedBufferSize::Unknown => frames,
        });
    }
    let _ = (host, supported, rate);
    cpal::BufferSize::Default
}

fn build_device_stream(
    device: &cpal::Device,
    host: cpal::HostId,
    make_renderer: impl FnOnce(OutputSpec) -> Renderer,
) -> Result<(cpal::Stream, OutputSpec)> {
    let supported = device
        .default_output_config()
        .map_err(EngineError::output("reading the default output format"))?;
    let mut config = supported.config();
    config.buffer_size = buffer_size(host, supported.buffer_size(), config.sample_rate);
    let spec = OutputSpec {
        rate: config.sample_rate,
        channels: usize::from(config.channels),
    };
    let renderer = make_renderer(spec);
    tracing::info!(
        device = %device,
        rate = spec.rate,
        channels = spec.channels,
        format = ?supported.sample_format(),
        buffer = ?config.buffer_size,
        "opening output device"
    );
    let stream = match supported.sample_format() {
        SampleFormat::F32 => build_stream::<f32>(device, config, renderer),
        SampleFormat::I16 => build_stream::<i16>(device, config, renderer),
        SampleFormat::U16 => build_stream::<u16>(device, config, renderer),
        SampleFormat::I32 => build_stream::<i32>(device, config, renderer),
        SampleFormat::F64 => build_stream::<f64>(device, config, renderer),
        other => Err(EngineError::OutputConfig(format!(
            "unsupported device sample format {other:?}"
        ))),
    }?;
    stream
        .play()
        .map_err(EngineError::output("starting the stream"))?;
    Ok((stream, spec))
}

fn build_stream<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut renderer: Renderer,
) -> Result<cpal::Stream>
where
    T: SizedSample + FromSample<f32>,
{
    // Allocated here, before the stream starts, so the callback never allocates.
    let mut scratch = vec![0.0f32; SCRATCH_SAMPLES];
    let channels = usize::from(config.channels).max(1);
    let shared = renderer.shared();
    let callback = move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
        // REALTIME: no allocation, locks, I/O, or logging in here.
        let block = (SCRATCH_SAMPLES / channels) * channels;
        for piece in out.chunks_mut(block) {
            let tmp = &mut scratch[..piece.len()];
            let _ = renderer.render(tmp);
            for (d, s) in piece.iter_mut().zip(tmp.iter()) {
                *d = T::from_sample(*s);
            }
        }
    };
    let on_error = move |err: cpal::Error| {
        // Runs on cpal's error path, not inside the data callback.
        match err.kind() {
            // A glitch; macOS reports one now and then under load.
            ErrorKind::Xrun => tracing::debug!(err = %err, "audio output glitch"),
            kind if stream_failed(kind) => {
                shared.output_failed.store(true, Ordering::Release);
                tracing::error!(err = %err, "audio output failed");
            }
            _ => tracing::info!(err = %err, "audio output notice"),
        }
    };
    device
        .build_output_stream::<T, _, _>(config, callback, on_error, None)
        .map_err(EngineError::output("opening the output stream"))
}

/// Whether an error from a running stream means it has stopped producing
/// sound. A glitch (xrun), a route change the stream followed, or a refused
/// realtime priority leave it playing. Kinds added to cpal later count as
/// failures.
pub(super) fn stream_failed(kind: ErrorKind) -> bool {
    !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied
    )
}
