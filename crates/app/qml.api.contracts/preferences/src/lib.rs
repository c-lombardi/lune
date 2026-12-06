//! What the `Preferences` API gives the QML bridge: the audio outputs QML
//! lists and picks, in `PreferencesDialog.qml`.
//!
//! [`OutputChoice`] lives in [`output_choice`].

pub mod output_choice;

pub use output_choice::OutputChoice;
