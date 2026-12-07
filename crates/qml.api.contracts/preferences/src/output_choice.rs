//! What `Preferences.qml` lists and picks for the audio output.

/// One entry of `Preferences.outputDevices`: a device's saved id, which
/// `setOutputDevice` picks, and the label QML shows for it. `None` is the
/// system default, and a saved device that isn't connected keeps its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputChoice {
    pub id: Option<String>,
    pub label: String,
}
