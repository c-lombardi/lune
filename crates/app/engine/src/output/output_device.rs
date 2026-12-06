use cpal::traits::{DeviceTrait, HostTrait};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputDevice {
    /// Stable across runs, so it can be saved.
    pub id: String,
    pub name: String,
}

/// The connected output devices. Slow on some systems, and it blocks for as
/// long as the sound server doesn't answer, so call it off the UI thread and
/// only when needed.
pub fn output_devices() -> Vec<OutputDevice> {
    match cpal::default_host().output_devices() {
        Ok(devices) => devices
            .filter_map(|device| {
                Some(OutputDevice {
                    id: device.id().ok()?.to_string(),
                    name: device.to_string(),
                })
            })
            .collect(),
        Err(err) => {
            tracing::warn!(%err, "could not list the audio outputs");
            Vec::new()
        }
    }
}
